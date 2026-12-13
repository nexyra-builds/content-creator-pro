"""Map a Jira CSV export to the CC register. Read-only local operation on Jira data."""
import argparse,csv,json,re,sys
from pathlib import Path
BASE=Path(__file__).resolve().parent
def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('export',type=Path,help='UTF-8 CSV with Summary and Issue key or Work item key')
    parser.add_argument('output',type=Path,help='New directory to create')
    ns=parser.parse_args()
    expected=json.loads((BASE/'trace/tickets.json').read_text(encoding='utf8'))
    mapping={}
    errors=[]
    with ns.export.open('r',encoding='utf-8-sig',newline='') as src:
        reader=csv.DictReader(src)
        names={n.strip().lower():n for n in reader.fieldnames or []}
        key=next((names[n] for n in ('issue key','work item key','key') if n in names),None)
        if not key or 'summary' not in names:sys.exit('Provide columns Summary and Issue key or Work item key.')
        for idx,r in enumerate(reader,2):
            text=(r[names['summary']] or '').strip()
            a=re.match(r'^(CC-\d+)\s*\|',text)
            if not a:continue
            code=a.group(1)
            ticket=(r[key] or '').strip()
            if not re.fullmatch(r'[A-Za-z][A-Za-z0-9_]*-[1-9]\d*',ticket):errors.append(f'Invalid key on row {idx}')
            if code not in expected:errors.append('Unexpected reference '+code)
            if code in mapping:errors.append('Duplicate reference '+code)
            if ticket in mapping.values():errors.append('Duplicate key '+ticket)
            mapping[code]=ticket
    if set(expected)-set(mapping):errors.append('Missing '+', '.join(sorted(set(expected)-set(mapping))))
    if errors:sys.exit('\n'.join(errors))
    ns.output.mkdir(parents=True,exist_ok=False)
    with (ns.output/'jira-keys.csv').open('x',encoding='utf-8',newline='') as dest:
        w=csv.writer(dest)
        w.writerow(['CC reference','Jira key'])
        w.writerows((item,mapping[item]) for item in expected)
    with (ns.output/'jira-dependencies.csv').open('x',encoding='utf-8',newline='') as dest:
        w=csv.writer(dest)
        w.writerow(['Prerequisite Jira key','Blocked Jira key','Prerequisite reference','Blocked reference'])
        for item,rec in expected.items():
            for dep in rec['deps']:
                w.writerow([mapping[dep],mapping[item],dep,item])
    print('Matched',len(mapping),'tasks. Review both local reports before linking issues. No Jira data was modified.')
if __name__=='__main__':main()
