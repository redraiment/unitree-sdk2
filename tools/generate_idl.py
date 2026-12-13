#!/usr/bin/env python3
"""根据 SDK2 C++ 头文件重新生成 DDS 绑定及独立的 XCDR1 测试数据。

默认读取仓库内 providers/unitree_sdk2 子模块，可用 --cpp /path/to/unitree_sdk2 覆盖。此维护工具不会由 Cargo 调用，
因此 SDK 用户无需安装 Python。以 C++ 成员声明及 XTypes 元数据为权威输入。
"""
from __future__ import annotations
import argparse
import shutil
import subprocess
import tempfile
from collections import defaultdict
from pathlib import Path
import re
import struct

ROOT = Path(__file__).resolve().parents[1]
PRIMITIVES = {'bool': 'bool', 'float': 'f32', 'double': 'f64'} | {
    f'{prefix}int{bits}_t': f'{"u" if prefix else "i"}{bits}'
    for prefix in ('u', '') for bits in (8, 16, 32, 64)
}
FORMAT = {'bool':'?', 'u8':'B', 'i8':'b', 'u16':'H', 'i16':'h',
          'u32':'I', 'i32':'i', 'u64':'Q', 'i64':'q', 'f32':'f', 'f64':'d'}
MODULES = {'unitree_api':'api', 'unitree_go':'go2', 'unitree_hg':'hg',
           'unitree_hg_doubleimu':'hg_doubleimu'}
TEST_DOMAINS = {'api': 221, 'go2': 222, 'hg': 223, 'hg_doubleimu': 224, 'ros2': 225}
RENAME = {'IMUState_':'ImuState', 'doubleIMUState_':'DoubleImuState',
          'Pose2D_':'Pose2d', 'String_':'StringMsg'}
KEYWORDS = {'fn', 'type', 'self', 'mod', 'use'}

def rust_name(name):
    return RENAME.get(name, name.removesuffix('_'))

def field_name(name):
    return f'r#{name}' if name in KEYWORDS else name

def parse_type(cpp):
    cpp = cpp.strip()
    if cpp in PRIMITIVES:
        return ('primitive', PRIMITIVES[cpp])
    if cpp == 'std::string':
        return ('string',)
    if cpp.startswith('std::array<'):
        inner, count = cpp[len('std::array<'):-1].rsplit(',', 1)
        return ('array', parse_type(inner), int(count.strip()))
    if cpp.startswith('std::vector<'):
        return ('sequence', parse_type(cpp[len('std::vector<'):-1]))
    if cpp.startswith('::'):
        return ('struct', cpp[2:])
    raise ValueError(f'Unsupported C++ type: {cpp}')

def rust_type(ty):
    if ty[0] == 'primitive':
        return ty[1]
    if ty[0] == 'string':
        return 'String'
    if ty[0] == 'array':
        return f'[{rust_type(ty[1])}; {ty[2]}]'
    if ty[0] == 'sequence':
        return f'Vec<{rust_type(ty[1])}>'
    if ty[0] == 'struct':
        parts = ty[1].split('::')
        return f'crate::protocol::idl::{MODULES.get(parts[0], "ros2")}::{rust_name(parts[-1])}'
    raise ValueError(ty)

def default_expr(ty):
    if ty[0] == 'array':
        return 'std::array::from_fn(|_| Default::default())'
    return 'Default::default()'

def parse_headers(cpp):
    out = []
    paths = sorted((cpp / 'include/unitree/idl').rglob('*.hpp'))
    paths += sorted((cpp / 'include/unitree/robot/internal/internal_idl_decl').glob('*.hpp'))
    for path in paths:
        source = path.read_text()
        cls = re.search(r'class (\w+)\s*\{\s*private:(.*?)public:', source, re.S)
        typename = re.search(r'::getTypeName\(\)\s*\{\s*return "([^"]+)"', source)[1]
        fields = []
        for line in cls[2].strip().splitlines():
            match = re.fullmatch(r'\s*(.+?)\s+(\w+)_\s*(?:=.*)?;\s*', line)
            if not match:
                raise ValueError(f'Unparsed field in {path}: {line}')
            fields.append((match[2], parse_type(match[1])))
        blobs = {}
        for kind in ('info', 'map'):
            body = re.search(rf'::type_{kind}_blob\(\)\s*\{{\s*static const uint8_t blob\[\] = \{{(.*?)\}};', source, re.S)[1]
            blob = bytes(int(n, 16) for n in re.findall(r'0x([0-9a-fA-F]{2})', body))
            declared = int(re.search(rf'::type_{kind}_blob_sz\(\) \{{ return (\d+);', source)[1])
            assert len(blob) == declared, path
            blobs[kind] = blob
        out.append({'name':rust_name(cls[1]), 'typename':typename, 'fields':fields,
                    'module':MODULES.get(typename.split('::')[0], 'ros2'),
                    'source':str(path.relative_to(cpp)), 'blobs':blobs})
    return out

class Sample:
    def __init__(self): self.seed = 0
    def value(self, ty):
        kind = ty[0]
        if kind == 'struct':
            return [(f, self.value(t)) for f, t in TYPES[ty[1]]['fields']]
        if kind in ('array', 'sequence'):
            return [self.value(ty[1]) for _ in range(ty[2] if kind == 'array' else 3)]
        self.seed += 1
        n = self.seed
        if kind == 'string': return f'Unitree-{n}-机器人'
        name = ty[1]
        if name == 'bool': return n % 2 == 1
        if name == 'f32': return n * 0.25 - 17.5
        if name == 'f64': return n * 0.125 - 71.25
        if name.startswith('u'):
            return (n * 131 + 17) % 2**int(name[1:])
        bits = int(name[1:])
        return ((n * 113 + 29) % 2**bits) - 2**(bits - 1)

class Cdr:
    def __init__(self): self.data = bytearray()
    def align(self, size): self.data.extend(bytes((-len(self.data)) % size))
    def write(self, ty, value):
        if ty[0] == 'primitive':
            fmt = FORMAT[ty[1]]
            self.align(struct.calcsize(fmt))
            self.data.extend(struct.pack('<' + fmt, value))
        elif ty[0] == 'string':
            raw = value.encode() + b'\0'
            self.write(('primitive', 'u32'), len(raw))
            self.data.extend(raw)
        elif ty[0] in ('array', 'sequence'):
            if ty[0] == 'sequence':
                self.write(('primitive', 'u32'), len(value))
            for element in value:
                self.write(ty[1], element)
        elif ty[0] == 'struct':
            for (_, field_type), (_, field_value) in zip(TYPES[ty[1]]['fields'], value):
                self.write(field_type, field_value)
        else:
            raise ValueError(ty)

def snake(name):
    name = re.sub(r'([A-Z]+)([A-Z][a-z])', r'\1_\2', name)
    return re.sub(r'([a-z0-9])([A-Z])', r'\1_\2', name).lower()

def generate(messages):
    by_module = defaultdict(list)
    target = ROOT / 'src/protocol/idl' / 'generated'
    for m in messages: by_module[m['module']].append(m)
    for module, items in by_module.items():
        lines = ['//! 与上游 C++ IDL 一致的 DDS 消息声明。',
                 '//! 使用 `cargo xtask generate-idl` 重新生成（默认读取 providers/unitree_sdk2）。', '']
        metadata = target / 'metadata' / module
        fixtures = target / 'fixtures' / module
        metadata.mkdir(parents=True, exist_ok=True)
        fixtures.mkdir(parents=True, exist_ok=True)
        for m in items:
            name = m['name']
            prefix = snake(name).upper()
            for kind, blob in m['blobs'].items():
                path = f'metadata/{module}/{name}.{kind}.bin'
                (target / path).write_bytes(blob)
                lines.append(f'const {prefix}_{kind.upper()}: &[u8] = include_bytes!("{path}");')
            lines += ['', f'/// `{m["typename"]}`，来源：`{m["source"]}`。',
                      f'#[derive(Clone, Debug, PartialEq{", Default" if not any(t[0] == "array" and t[2] > 32 for _, t in m["fields"]) else ""})]',
                      f'pub struct {name} {{']
            lines += [f'    pub {field_name(f)}: {rust_type(t)},' for f, t in m['fields']]
            lines += ['}', '']
            if any(t[0] == 'array' and t[2] > 32 for _, t in m['fields']):
                lines += [f'impl Default for {name} {{', '    fn default() -> Self {', '        Self {']
                lines += [f'            {field_name(f)}: {default_expr(t)},' for f, t in m['fields']]
                lines += ['        }', '    }', '}', '']
            lines += ['crate::impl_dds_type!(',
                      f'    {name}, Native{name}, "{m["typename"]}", {prefix}_INFO, {prefix}_MAP, {{']
            lines += [f'        {field_name(f)}: {rust_type(t)},' for f, t in m['fields']]
            lines += ['    }', ');', '']
        lines += ['#[cfg(test)]', 'mod tests {']
        lines += [f'    use super::{m["name"]};' for m in items]
        lines += ['    use crate::testing::idl::Sample;', '    use crate::testing::idl::check;', '']
        for m in items:
            name = m['name']
            lines += [f'    impl Sample for {name} {{', '        fn sample(seed: &mut u64) -> Self {', '            Self {']
            lines += [f'                {field_name(f)}: Sample::sample(seed),' for f, _ in m['fields']]
            lines += ['            }', '        }', '    }', '', '    #[test]', f'    fn {snake(name)}_cpp_wire_contract() {{',
                      f'        check::<{name}>("{m["typename"]}", include_bytes!("fixtures/{module}/{name}.cdr"));', '    }', '']
            ty = ('struct', m['typename'])
            sample = Sample().value(ty)
            cdr = Cdr()
            cdr.write(ty, sample)
            (fixtures / f'{name}.cdr').write_bytes(cdr.data)
        lines += ['    #[tokio::test]', '    async fn cpp_metadata_creates_native_topics() {',
                  f'        let factory = crate::testing::transport::factory({TEST_DOMAINS[module]}, crate::transport::ChannelQos::default()).await;']
        for m in items:
            lines.append(f'        crate::testing::idl::native_roundtrip::<{m["name"]}>(&factory, "sdk2_schema_{module}_{m["name"]}").await;')
        lines += ['        factory.close().await.unwrap();', '    }', '}', '']
        (target / f'{module}.rs').write_text('\n'.join(lines))
    if shutil.which('rustfmt'):
        subprocess.run(['rustfmt', '--edition', '2024', *[str(target / f'{m}.rs') for m in by_module]], check=True)
    print(f'Generated {len(messages)} messages in {len(by_module)} modules with C++ XTypes metadata and independent XCDR1 fixtures.')

def assign(ty,value,expr):
    if ty[0]=='struct':
        return ''.join(assign(t,v,f'{expr}.{f}()') for (f,t),(_,v) in zip(TYPES[ty[1]]['fields'],value))
    if ty[0]=='array': return ''.join(assign(ty[1],v,f'{expr}[{i}]') for i,v in enumerate(value))
    if ty[0]=='primitive':
        if ty[1]=='f32': literal=f'{value}f'
        elif ty[1]=='f64': literal=str(value)
        elif ty[1].startswith('u'): literal=f'{value}ULL'
        else: literal=f'({value}LL)'
        return f'    {expr} = {literal};\n'
    raise ValueError(ty)


def generate_cpp_crc(cpp):
    """编译上游类，验证原生数据包的 ABI 和 CRC。"""
    import os
    compiler = os.environ.get('CXX', 'clang++')
    head='''#include <cstdio>
    #include <cstring>
    #include <type_traits>
    #include <unitree/idl/go2/LowCmd_.hpp>
    #include <unitree/idl/go2/LowState_.hpp>
    #include <unitree/idl/hg/LowCmd_.hpp>
    #include <unitree/idl/hg/LowState_.hpp>
    #include <unitree/dds_wrapper/common/crc.h>
    int main() {\n'''
    body=''
    for module, namespace in [('go2','unitree_go'),('hg','unitree_hg')]:
     for name in ['LowCmd','LowState']:
        full=f'{namespace}::msg::dds_::{name}_'
        ty=('struct',full);value=Sample().value(ty)
        path=ROOT/f'src/protocol/idl/fixtures/{module}/{name}.memory'
        body+=f'{{\n{full} value;\nstatic_assert(std::is_trivially_copyable<decltype(value)>::value);\nstd::memset(&value, 0, sizeof(value));\n'
        body+=assign(ty,value,'value')
        body+=f'FILE *out = std::fopen("{path}", "wb");\nstd::fwrite(&value, sizeof(value), 1, out);\nstd::fclose(out);\n'
        body+=f'std::printf("{module}/{name} %zu %08x\\n",sizeof(value),crc32_core(reinterpret_cast<uint32_t*>(&value), sizeof(value)/4-1));\n}}\n'
    with tempfile.TemporaryDirectory(prefix='unitree-cpp-crc-') as temporary:
        directory = Path(temporary)
        (directory / 'cpp_vectors.cpp').write_text(head+body+'}\n')
        subprocess.run([compiler,'-std=c++17','-I'+str(cpp/'include'),'-I'+str(cpp/'thirdparty/include'),'-I'+str(cpp/'thirdparty/include/ddscxx'),str(directory / 'cpp_vectors.cpp'),'-o',str(directory / 'cpp_vectors')],check=True)
        subprocess.run([str(directory / 'cpp_vectors')],check=True)

if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--cpp', type=Path, default=ROOT / 'providers' / 'unitree_sdk2')
    parser.add_argument('--cpp-crc', action='store_true', help='Also compile C++ to regenerate CRC memory fixtures')
    args = parser.parse_args()
    headers = args.cpp.resolve() / 'include' / 'unitree' / 'idl'
    if not headers.is_dir():
        parser.error(f'{args.cpp} 缺少 include/unitree/idl；先运行 git submodule update --init --recursive')
    messages = parse_headers(args.cpp.resolve())
    TYPES = {m['typename']: m for m in messages}
    generate(messages)
    if args.cpp_crc:
        generate_cpp_crc(args.cpp.resolve())
