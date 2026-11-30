#!/usr/bin/env python3
"""Run the current Xenora probe across explicitly supplied test images.
Use independently authored or otherwise authorized fixtures only. Reports stay local.
Static registry coverage is not package binding or successful execution.
"""
import argparse
import collections
import csv
import datetime
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

GOOD = {'implemented', 'partial'}
FIELDS = {'module','symbol_or_ordinal','import_table','implementation_status','import_kind'}

def summarize(rows):
    counts = collections.Counter()
    missing = collections.Counter()
    keys = set()
    delayed = 0
    for r in rows:
        if r['import_table'] == 'delayed':
            delayed += 1
            continue
        status = r['implementation_status'].strip().lower() or 'missing'
        counts[status] += 1
        if status not in GOOD:
            lib = r['module'].lower()
            missing[lib] += 1
            keys.add((lib,r['symbol_or_ordinal'],r['import_kind']))
    return dict(ordinary_slots=sum(counts.values()), delayed_slots=delayed,
                statuses=dict(counts), missing_slots=sum(missing.values()),
                missing_by_module=dict(missing.most_common()), missing_keys=sorted(keys))

def read_rows(path):
    with path.open(newline='',encoding='utf-8') as f:
        r = csv.DictReader(f)
        if not FIELDS.issubset(r.fieldnames or []):
            raise ValueError('Unexpected probe CSV schema')
        return list(r)

def run(command, logfile, timeout):
    with logfile.open('w', encoding='utf-8') as log:
        try:
            p = subprocess.run([str(x) for x in command], stdout=log, stderr=subprocess.STDOUT,
                               timeout=timeout, check=False)
            return p.returncode
        except subprocess.TimeoutExpired:
            log.write('\nHost-side timeout\n')
            return 124

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--pe',type=Path,required=True,help='Authorized fixture executable')
    p.add_argument('--package',type=Path,action='append',default=[],help='Explicit authorized companion fixture DLL; repeat as needed')
    p.add_argument('--run',action='store_true',help='Run the explicitly supplied authorized fixture package after static checks')
    p.add_argument('--binary',type=Path,default=Path('target/aarch64-apple-darwin/release/xenora'))
    p.add_argument('--wall-seconds',type=int,default=15)
    a=p.parse_args()
    if not 1 <= a.wall_seconds <= 60: p.error('--wall-seconds must be 1..60')
    binary=a.binary.resolve(); images=[v.resolve() for v in [a.pe,*a.package]]
    if not binary.is_file(): p.error('Build the release CLI first')
    if len(images)>65 or not all(v.is_file() for v in images): p.error('Supply up to 65 existing explicit PE paths')
    if len({v.name.lower() for v in images}) != len(images): p.error('Duplicate module basename')
    out=Path('artifacts')/('wave31-'+datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%S%fZ'))
    out.mkdir(parents=True,exist_ok=False)
    result={'scope':'static registry probe; not package binding','images':[],'startup':None}
    unique=set(); all_missing=collections.Counter(); failed=False
    for i,image in enumerate(images):
        dest=out/f'image-{i:02d}'; dest.mkdir()
        code=run([binary,'probe','--pe',image,'--mode','static','--report',dest],dest/'probe.log',120)
        item={'image':image.name,'probe_exit':code}
        try:
            if code!=0: raise ValueError('Probe failed')
            data=summarize(read_rows(dest/'imports.csv'))
            item.update(data)
            metadata=json.loads((dest/'candidate_static_report.json').read_text())
            item['reported_unresolved_imports']=metadata.get('unresolved_imports')
            item['first_unsupported_dbt_rva']=metadata.get('first_unsupported_dbt_rva')
            item['tls_callbacks_count']=metadata.get('tls_callbacks_count')
            unique.update(tuple(k) for k in data['missing_keys']); all_missing.update(data['missing_by_module'])
            print(f"{image.name}: {data['missing_slots']} missing/non-operational ordinary slots")
        except (OSError,ValueError,KeyError) as e:
            item['error']=str(e); failed=True; print(f'{image.name}: probe incomplete: {e}',file=sys.stderr)
        result['images'].append(item)
    result['unique_missing_registry_keys']=sorted(unique)
    result['missing_slot_counts_by_module']=dict(all_missing.most_common())
    result['complete']=not failed
    if a.run and not failed:
        cmd=[binary,'run','--pe',images[0],'--experimental','--startup-report','--wall-seconds',str(a.wall_seconds),'--max-steps','1000000']
        for image in images[1:]: cmd += ['--package',image]
        code=run(cmd,out/'startup.log',a.wall_seconds+15)
        result['startup']={'exit':code,'log':'startup.log','note':'Exit code alone is not evidence of a frame or successful application boot.'}
        print('Startup exit:',code)
    (out/'report.json').write_text(json.dumps(result,indent=2)+'\n',encoding='utf-8')
    print('Unique missing registry keys:',len(unique),'(across successfully probed images)')
    print('Evidence:',out)
    return int(failed or (result['startup'] is not None and result['startup']['exit'] != 0))

class Tests(unittest.TestCase):
    def test_ordinary_and_delay(self):
        def row(lib,symbol,status,table='ordinary',kind='name'):
            return dict(module=lib,symbol_or_ordinal=symbol,implementation_status=status,import_table=table,import_kind=kind)
        d=summarize([row('A.DLL','F','partial'),row('a.dll','G','missing'),row('A.DLL','G','missing'),row('a.dll','G','missing','delayed'),row('B.DLL','Ordinal#1','unsupported',kind='ordinal')])
        self.assertEqual(d['ordinary_slots'],4);self.assertEqual(d['delayed_slots'],1)
        self.assertEqual(d['missing_slots'],3);self.assertEqual(len(d['missing_keys']),2)
        self.assertEqual(d['missing_by_module'],{'a.dll':2,'b.dll':1})
    def test_schema(self):
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp)/'imports.csv';p.write_text('bad,header\n')
            with self.assertRaises(ValueError):read_rows(p)
    def test_stub(self):
        d=summarize([dict(module='a',symbol_or_ordinal='X',implementation_status='stub',import_table='ordinary',import_kind='name')])
        self.assertEqual(d['missing_slots'],1)

if __name__=='__main__':
    if sys.argv[1:]==['--self-test']:
        unittest.main(argv=[sys.argv[0]])
    else:
        sys.exit(main())
