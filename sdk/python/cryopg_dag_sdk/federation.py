"""Versioned neutral federation contract; no remote repository access."""
from . import DagError
from .wire import decode

def accept_manifest(raw):
    if not isinstance(raw,bytes) or len(raw)>4096:
        raise DagError("manifest limit")
    try:
        value=decode(raw)
    except ValueError as exc:
        raise DagError("invalid manifest") from exc
    if not isinstance(value,dict) or set(value)!={"contractVersion","irVersion","apiVersion","capabilities","transport","permissions"}:
        raise DagError("manifest fields")
    if any(type(value[k]) is not int or value[k]!=1 for k in ("contractVersion","irVersion","apiVersion")):
        raise DagError("incompatible contract version")
    if value["capabilities"]!=["graph.analyze"] or value["transport"]!="local-binary":
        raise DagError("unsupported capability or transport")
    p=value["permissions"]
    if not isinstance(p,dict) or set(p)!={"execute","network"} or p["execute"] is not False or p["network"] is not False:
        raise DagError("permission escalation denied")
    return value

def analyze(client,manifest,ir):
    accept_manifest(manifest)
    return client.analyze(ir)
