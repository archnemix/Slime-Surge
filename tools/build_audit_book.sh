#!/usr/bin/env bash
# Regenerates docs/audit/SLIME_SURGE_FULL_AUDIT.md from the split docs.
set -euo pipefail
cd "$(dirname "$0")/.."
python3 - <<'PY'
import glob, datetime
files = sorted(f for f in glob.glob('docs/audit/*.md') if 'FULL_AUDIT' not in f)
out = ['# Slime Surge — Full Audit & Plan (single document)', '',
       '> Generated from the split files — edit those, then re-run `tools/build_audit_book.sh`.',
       f'> Last generated: {datetime.date.today()}. Contents: {len(files)} sections.', '',
       '## Contents', '', '| § | Document | Lines |', '| --- | --- | --- |']
for i, f in enumerate(files, 1):
    src = f.split('/')[-1]
    out.append(f'| {i} | [`{src}`](./{src}) | {len(open(f).read().splitlines())} |')
out += ['', '---', '']
for f in files:
    out += [f'<a id="{f.split("/")[-1]}"></a>', '', f'# 📄 {f.split("/")[-1]}', '',
            open(f).read().rstrip(), '']
open('docs/audit/SLIME_SURGE_FULL_AUDIT.md', 'w').write('\n'.join(out))
print('wrote docs/audit/SLIME_SURGE_FULL_AUDIT.md', len(files), 'sections')
PY
