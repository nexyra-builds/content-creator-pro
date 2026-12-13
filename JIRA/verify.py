"""Read-only local validation for the shipped Jira mapping. Python 3.10+ standard library."""
from pathlib import Path
from zipfile import ZipFile
import csv,io,json,re,hashlib
from html.parser import HTMLParser
root=Path(__file__).resolve().parent
trace=root/'trace'
def check(condition,why):
    if not condition:raise ValueError(why)
def sha(b):return hashlib.sha256(b).hexdigest()
def load(k):return json.loads((trace/(k+'.json')).read_text('utf8'))
def rows(b):return list(csv.DictReader(io.StringIO(b.decode('utf-8-sig'),newline='')))
def refs(v,label='reference'):
    check(v and set(v)<=ids,label+' has an absent or unknown ticket')
def leaf(d,path=''):
    if isinstance(d,(dict,list)) and d:
        for key,value in (d.items() if isinstance(d,dict) else enumerate(d)):
            yield from leaf(value,path+'/'+str(key).replace('~','~0').replace('/','~1'))
    else:yield path,d
class Guide(HTMLParser):
    def __init__(self):
        super().__init__();self.ids=set();self.urls=set()
    def handle_starttag(self,tag,attrs):
        a=dict(attrs)
        if a.get('id'):self.ids.add(a['id'])
        if tag=='a' and a.get('target') and a.get('href'):self.urls.add(a['href'])
hashes=load('input-hashes')
kit=next((root/'inputs').glob('*.zip'))
check(sha(kit.read_bytes())==hashes[kit.name],'Kit integrity')
def unpack(z):
    with ZipFile(z) as f:
        check(f.testzip() is None,'ZIP CRC')
        return {p.split('/',1)[1]:f.read(p) for p in f.namelist() if not p.endswith('/')}
a=unpack(kit)
source=next(x for x in a if x.endswith('-source.zip'))
src=unpack(io.BytesIO(a[source]))
tasks=load('tickets');ids=set(tasks)
imported=rows((root/'content-creator-pro-jira-import.csv').read_bytes())
expect=['CC-'+str(i).zfill(2) for i in range(1,280)]
check(list(tasks)==expect and len(imported)==len(expect),'Task count or numbering')
checks=0
for i,key in enumerate(expect):
    row=imported[i];d=tasks[key]
    check(row['Issue Type']=='Task' and row['Summary']==key+' | '+d['title'] and row['Labels']=='ccp-l'+d['lesson'],key+' metadata')
    check(d['id']==key and d['sources'] and d['plan'] and d['prod'] and d['ccp'],key+' ticket source')
    check(len(d['checks'])>=4 and len(set(d['checks']))==len(d['checks']),key+' checklist')
    check(all(s and s in row['Description'] for s in [d['what'],d['outcome'],d['test'],d['evidence'],*d['deps'],*d['ccp'],*d['prod']]),key+' CSV tags or content')
    md=(root/'tickets'/(key+'.md')).read_text('utf8')
    check(all('[ ] '+t in row['Description'] and '- [ ] '+t in md for t in d['checks']),key+' checklist parity')
    check(set(d['deps'])<=set(expect[:i]),key+' prerequisite out of order or cyclic')
    check(set(d['blocks'])=={b for b,r in tasks.items() if key in r['deps']},key+' backlink mismatch')
    checks+=len(d['checks'])
check(checks==1673,'Checklist total')
deps=rows((trace/'dependencies.csv').read_bytes())
pairs={(d['Prerequisite'],d['Blocked ticket']) for d in deps}
check(len(pairs)==len(deps)==1177 and pairs=={(v,k) for k,r in tasks.items() for v in r['deps']},'Dependency list')
ancestors={expect[-1]}
for item in reversed(expect):
    if item in ancestors:ancestors.update(tasks[item]['deps'])
check(ancestors==ids,'Ticket disconnected from release decision')
print('PASS   279 contiguous references, 1,673 distinct-in-ticket checks, 1,177 acyclic prerequisites')
print('PASS   All tickets reach CC-279 and agree across CSV, Markdown checklists and ticket JSON')
caps=load('capabilities');workflows=load('workflows')
a1=rows(a['inputs/AUTOMATION_MATRIX.csv']);a2=rows(a['inputs/FEATURE_GAP_MATRIX.csv'])
a3=rows(a['inputs/content-creator-pro-production-checklist.csv'])
check(len(a1)==len(a2)==len(caps)==56 and len(a3)==len(workflows)==44,'Matrix sizes')
check(len({x['id'] for x in caps})==56,'Unique original requirements')
for r in caps:
    refs(r['tickets'])
    check(r['lead'] in r['work'] and r['id'] in tasks[r['lead']]['lead'],r['id']+' lead')
    check(r['automation']==a1[r['automationRow']-2] and r['gap']==a2[r['gapRow']-2],r['id']+' matrix fields')
    check(r['automation']['ID']==r['gap']['ID']==r['id'],r['id']+' original ID')
    check(all(r['id'] in tasks[k]['ccp'] for k in r['tickets']),r['id']+' reference')
for i,r in enumerate(workflows):
    refs(r['tickets']);refs(r['work'])
    check(r['requirement']==a3[i] and r['id']==a3[i]['ID'] and r['lead']=='CC-'+str(235+i),r['id']+' workflow')
    check(set(r['work'])==set(tasks[r['lead']]['deps']),r['id']+' workflow dependencies')
    for c in re.findall(r'CCP-[B0-9]\d\d',a3[i]['Original_requirement_IDs']):
        check(any(c in tasks[z]['ccp'] for z in r['work']) and c in tasks[r['lead']]['ccp'],r['id']+' -> '+c)
print('PASS   56 automation records, 56 gap records and 44 production records with source fields and original relationships')
for label,archive in [('kit',a),('nested',src)]:
    rows0=load('archive-members')[label]
    check(set(archive)==set(rows0),label+' members')
    for p,b in archive.items():
        refs(rows0[p]['tickets'],p);check(sha(b)==rows0[p]['sha256'],p)
print('PASS   27 kit files and 82 nested source files, names and SHA-256 digests')
lines=load('source-lines');n=0
for fn,recs in lines.items():
    b=a.get(fn) or a.get('inputs/'+fn) or (root/'inputs'/fn).read_bytes()
    if fn in hashes:check(sha(b)==hashes[fn],fn)
    orig={i:t for i,t in enumerate(b.decode('utf-8-sig').splitlines(),1) if t.strip()}
    check(orig=={r['line']:r['text'] for r in recs},fn+' text')
    for t in recs:refs(t['tickets'],fn)
    n+=len(recs)
check(n==2751 and len(lines)==11,'Source line counts')
g=Guide();g.feed(a['content-creator-pro-engineering-guide.html'].decode('utf8'))
for fn,expected in [('guide-anchors',g.ids),('guide-urls',g.urls)]:
    grp=load(fn)
    check({t.lstrip('#') for t in grp}==expected,fn+' coverage')
    for t in grp.values():refs(t['tickets'],fn)
print('PASS   2,751 nonblank lines across 11 files, 114 guide identifiers and 78 distinct external guide URLs')
man=json.loads(a['inputs/MANIM_TOOLS.json'])
tools=load('manim-tools');schema=load('manim-schema')
check(len(tools)==len(man['tools'])==19 and {s['pointer']:s['value'] for s in schema}==dict(leaf(man)),'Manim interface')
for i,t in enumerate(tools):
    check(t['id']==man['tools'][i]['name'] and t['pointer']=='/tools/'+str(i) and t['pointer']==tasks[t['lead']]['pointer'],'Tool link')
for r in schema:
    refs(r['tickets'])
    if r['pointer'].startswith('/tools/'):
        i=int(r['pointer'].split('/')[2]);check(tools[i]['lead'] in r['tickets'],r['pointer'])
print('PASS   19 Manim tool tickets and',len(schema),'terminal JSON paths, including empty containers')
for fn,count in [('professional-comparison',21),('release-artifacts',9),('first-changes-and-checkpoints',14)]:
    grp=load(fn);check(len(grp)==count,fn)
    for r in grp:refs(r['tickets'],fn)
check(len(set(x['build'] for x in load('release-artifacts')))==9,'Package build mapping')
check({x['id'] for x in load('professional-comparison')}==set(re.findall(r'\| (FCP-\d\d) \|',a['inputs/FEATURE_GAP_AUDIT.md'].decode('utf8'))),'Comparison inventory')
tracecsv=rows((trace/'source-to-ticket.csv').read_bytes())
for r in tracecsv:refs(r['CC references'].split(', '))
check(len(tracecsv)==7837,'Trace CSV')
print('PASS   21 FCP comparisons, 9 artifact assignments, 6 checkpoints, 8 initial changes and 7,837 trace rows')
print('These checks validate references and retained data. Product implementation, Jira import, platform performance and release acceptance require separate evidence.')
