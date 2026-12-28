import pathlib
import re
import sys

files = [p for a in sys.argv[1:] for p in sorted(pathlib.Path(a).rglob('*')) if p.suffix in ('.c', '.h', '.S', '.s', '.template')]
all_lines = code = 0
for p in files:
    t = p.read_text(errors='replace')
    all_lines += t.count('\n')
    t = re.sub(r'"(?:\\.|[^"\\\n])*"|/\*.*?\*/|//[^\n]*', lambda m: m[0] if m[0][0] == '"' else '\n' if '\n' in m[0] else ' ', t, flags=re.S)
    code += sum(1 for line in t.split('\n') if line.strip())
print(f'LINES {" ".join(sys.argv[1:])}: {len(files)} files, {all_lines} lines, {code} without comments and blanks')
