"""Build two deterministic public tracked-source archives; emit limited SPDX source inventory."""
from datetime import datetime, timezone
import gzip
import hashlib
import io
import json
from pathlib import Path, PurePosixPath
import subprocess
import sys
import tarfile

ROOT=Path(__file__).resolve().parents[1]
def git(*args):
    return subprocess.check_output(["git",*args],cwd=ROOT,timeout=20)
def sha(data,kind="sha256"):
    return hashlib.new(kind,data).hexdigest()

def entries():
    items=[]
    total=0
    for row in git("ls-tree","-r","-z","HEAD").split(b"\0"):
        if not row:continue
        info,raw_path=row.split(b"\t",1)
        mode,kind,oid=info.decode("ascii").split()
        path=raw_path.decode("utf-8")
        p=PurePosixPath(path)
        if kind!="blob" or mode not in ("100644","100755") or p.is_absolute() or ".." in p.parts or ".git" in p.parts:
            raise ValueError("unsupported source entry")
        size=int(git("cat-file","-s",oid))
        total+=size
        if len(items)>=2000 or total>32*1024*1024:
            raise ValueError("source archive limit")
        data=git("cat-file","blob",oid)
        if len(data)!=size:raise ValueError("source size mismatch")
        items.append((path,int(mode[-3:],8),data))
    return sorted(items)

def archive(items):
    output=io.BytesIO()
    with gzip.GzipFile(filename="",fileobj=output,mode="wb",mtime=0) as compressed:
        with tarfile.open(fileobj=compressed,mode="w",format=tarfile.PAX_FORMAT) as tar:
            for path,mode,data in items:
                entry=tarfile.TarInfo("cryopg-dag-0.1.0/"+path)
                entry.size=len(data);entry.mode=mode;entry.mtime=0
                entry.uid=entry.gid=0;entry.uname=entry.gname=""
                tar.addfile(entry,io.BytesIO(data))
    return output.getvalue()

def inventory(items,commit):
    files=[]
    relationships=[{"spdxElementId":"SPDXRef-DOCUMENT","relationshipType":"DESCRIBES","relatedSpdxElement":"SPDXRef-Package-Root"}]
    for i,(path,_,data) in enumerate(items):
        fid=f"SPDXRef-File-{i+1}"
        files.append({"fileName":"./"+path,"SPDXID":fid,
                      "checksums":[{"algorithm":"SHA1","checksumValue":sha(data,"sha1")},{"algorithm":"SHA256","checksumValue":sha(data)}],
                      "licenseConcluded":"NOASSERTION","licenseInfoInFiles":["NOASSERTION"],"copyrightText":"NOASSERTION"})
        relationships.append({"spdxElementId":"SPDXRef-Package-Root","relationshipType":"CONTAINS","relatedSpdxElement":fid})
    verification=sha("".join(sorted(sha(data,"sha1") for _,_,data in items)).encode(),"sha1")
    packages=[{"name":"cryopg-dag","SPDXID":"SPDXRef-Package-Root","versionInfo":"0.1.0","downloadLocation":"NOASSERTION","filesAnalyzed":True,
               "packageVerificationCode":{"packageVerificationCodeValue":verification},"licenseInfoFromFiles":["NOASSERTION"],
               "licenseConcluded":"NOASSERTION","licenseDeclared":"NOASSERTION","copyrightText":"NOASSERTION"}]
    for name,pid in (("cryopg-dag-wasm","Wasm"),("cryopg-dag-sdk","Python"),("@cryopg/dag-sdk","Node")):
        sid="SPDXRef-Package-"+pid
        packages.append({"name":name,"SPDXID":sid,"versionInfo":"0.1.0","downloadLocation":"NOASSERTION","filesAnalyzed":False,
                         "licenseConcluded":"NOASSERTION","licenseDeclared":"NOASSERTION","copyrightText":"NOASSERTION"})
        relationships.append({"spdxElementId":"SPDXRef-DOCUMENT","relationshipType":"DESCRIBES","relatedSpdxElement":sid})
    created=datetime.fromtimestamp(int(git("show","-s","--format=%ct",commit)),timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    return {"spdxVersion":"SPDX-2.3","dataLicense":"CC0-1.0","SPDXID":"SPDXRef-DOCUMENT",
            "name":"CryoPG DAG tracked source inventory","documentNamespace":"https://github.com/Pierreg99/CryoPG-DAG/sbom/"+commit,
            "creationInfo":{"created":created,"creators":["Tool: cryopg-source-inventory-1"]},
            "comment":"Source inventory only. No OS, runtime binary, external toolchain or license clearance assertion.",
            "packages":packages,"files":files,"relationships":relationships}

def main():
    out=Path(sys.argv[1]);out.mkdir(parents=True,exist_ok=True)
    items=entries();commit=git("rev-parse","HEAD").decode().strip()
    first=archive(items);second=archive(entries())
    if first!=second:raise SystemExit("SOURCE_REPRODUCIBILITY_FAIL")
    expected={f"cryopg-dag-0.1.0/{p}":sha(d) for p,_,d in items}
    with tarfile.open(fileobj=io.BytesIO(first),mode="r:gz") as t:
        actual={entry.name:sha(t.extractfile(entry).read()) for entry in t.getmembers() if entry.isfile()}
    if expected!=actual:raise SystemExit("SOURCE_ARCHIVE_CONTENT_FAIL")
    (out/"cryopg-dag-0.1.0-source.tar.gz").write_bytes(first)
    (out/"sbom-source.spdx.json").write_text(json.dumps(inventory(items,commit),sort_keys=True,indent=2)+"\n",encoding="utf-8")
    print(f"SOURCE_REPRODUCIBILITY_PASS files={len(items)} sha256={sha(first)}")
    print("SOURCE_SBOM_GENERATED (limited source inventory; external schema/license/runtime review open)")

if __name__=="__main__":main()
