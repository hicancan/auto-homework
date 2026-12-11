# Dev helper only. Synthetic inputs, hand-specified expectations (no calls to StuDev).
import json
from pathlib import Path
v=[]
def case(op, name, args, want): v.append(dict(case=name,operation=op,args=args,expected=want))
def row(key,sid,expected=True,sub='',status='missing',late=False,when='',**more):
    d=dict(id=key,studentId=sid,expected=expected,status=status,late=late,**more)
    if sub: d.update(submissionId=sub,submittedAt=when)
    return d
a=row('A','A'); b=row('B','B'); c=row('C','C')
r1=row('1','A',True,'s1','submitted',False,'2026-12-11T08:00:00Z')
r2=row('2','A',True,'s2','rejected',True,'2026-12-11T08:00:00Z')
out=row('3','Z',False,'s3','submitted',False,'2026-12-11T08:01:00Z')
partial=row('4','B',True,'s4','accepted',False,'2026-12-11T08:02:00Z',complete=False)
def prog(name,rs,selected,total,submitted,missing,late,records,expected):
    case('collectionProgress', name, [rs,selected],dict(counts=dict(total=total,submitted=submitted,missing=missing,late=late,records=records),missingRows=expected))
prog('selected: empty round',[],True,0,0,0,0,0,[])
prog('open: unknown denominator',[],False,None,0,None,0,0,[])
rs=[b,r2,c,a,r1,r2,out,partial]
prog('selected: off-roster records, rejected-but-complete, equal timestamp tie, duplicate id',rs,True,3,1,2,1,3,[b,c])
prog('open: distinct persons vs records',rs,False,None,2,None,1,3,[])
prog('upload not committed', [a,row('p','A',True,'upload','uploading')],True,1,0,1,0,0,[a])
t='2026-12-11T08:00:00.000Z'; at=1796976000000
from datetime import datetime
at=int(datetime.fromisoformat(t.replace('Z','+00:00')).timestamp()*1000)
for offset, exp in [(-1,False),(0,True),(1,True)]: case('deadlineReached',f'deadline {offset:+d} ms',[t,at+offset],exp)
for policy,state,offset,exp in [('strict','published',-1,True),('strict','published',0,False),('allow-late','published',0,True),('closed','published',-1,False),('allow-late','draft',1,False),('allow-late','closed',1,False)]:
    case('roundAcceptsSubmissions',f'round: {policy}/{state}/{offset}',[dict(status=state),dict(deadline=t,policy=policy),at+offset],exp)
m1=dict(organizationId='o1',startsOn='2026-01-01',endsBefore='2026-12-11'); m2=dict(organizationId='o2',startsOn='2026-12-11',endsBefore='2027-01-01')
case('activeMemberships','half-open appointment dates',[[m1,m2,dict(organizationId='o3')],'2026-12-11'],[m2,dict(organizationId='o3')])
case('chinaDay','Shanghai local midnight',['2026-12-10T16:00:00.000Z'], '2026-12-11') # epoch number for Intl
v[-1]['args']=[int(datetime.fromisoformat('2026-12-10T16:00:00+00:00').timestamp()*1000)]
case('isSemester','consecutive academic years',['2026-2027-2'],True)
case('isSemester','invalid academic years',['2026-2028-1'],False)
case('zipSegment','Windows reserved path segment',['CON.txt'],'_CON.txt')
case('zipSegment','filename safety',[' .a/b? .'],'a_b_')
case('archiveAttachmentName','receipt and export shared filename',[dict(name='Survey',attachmentNamePattern='{学号}_{班级}_{原文件名}',recipients=[]),dict(label='R'),dict(studentId='S001',fields=[]),dict(name='report.pdf',fieldId='f')],'S001_待核对_report.pdf')
Path(__file__).with_name('studev-vectors.json').write_text(json.dumps({'sourceCommit':'abaf5bdc8858a3688b43b29d856641f3c6d18f5e','vectors':v},ensure_ascii=False,indent=2)+'\n')
