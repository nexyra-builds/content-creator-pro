"""Exercise the post-import crosswalk with simulated Jira exports."""
import csv,json,subprocess,sys,tempfile
from pathlib import Path
here=Path(__file__).resolve().parent
records=json.loads((here/'trace/tickets.json').read_text('utf-8'))
oks=[[f'TEST-{n*3}',k+' | '+v['title']] for n,(k,v) in enumerate(records.items(),1)][::-1]
with tempfile.TemporaryDirectory() as td:
    folder=Path(td)
    for name,success,rows in [('reordered export',True,oks),('missing reference',False,oks[:-1]),('duplicate reference',False,oks+[oks[2]]),('blank key',False,oks[:-1]+[['',oks[-1][1]]]),('duplicate key',False,oks[:-1]+[[oks[0][0],oks[-1][1]]]),('unexpected CC number',False,oks+[['TEST-1','CC-990 | Added']])]:
        with (folder/'in.csv').open('w',encoding='utf-8-sig',newline='') as f:
            w=csv.writer(f);w.writerow(['Issue key','Summary']);w.writerows(rows)
        proc=subprocess.run([sys.executable,str(here/'reconcile.py'),str(folder/'in.csv'),str(folder/name)],capture_output=True,text=True)
        if (proc.returncode==0)!=success:raise RuntimeError(name+' '+proc.stderr)
        if success:
            def read(file):
                with (folder/name/file).open(encoding='utf8',newline='') as f:return list(csv.DictReader(f))
            mapping=read('jira-keys.csv')
            links=read('jira-dependencies.csv')
            if len(mapping)!=279 or len(links)!=1177 or mapping[0]['Jira key']!='TEST-3':raise ValueError('Wrong mapping')
        elif (folder/name).exists():raise ValueError('Partial report was created')
        print('PASS  '+name)
