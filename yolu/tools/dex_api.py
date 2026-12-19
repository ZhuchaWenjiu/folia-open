import struct, sys, json

d = open(sys.argv[1], 'rb').read()
string_ids_size, string_ids_off = struct.unpack_from('<II', d, 0x38)
type_ids_size, type_ids_off = struct.unpack_from('<II', d, 0x40)
proto_ids_size, proto_ids_off = struct.unpack_from('<II', d, 0x48)
field_ids_size, field_ids_off = struct.unpack_from('<II', d, 0x50)
method_ids_size, method_ids_off = struct.unpack_from('<II', d, 0x58)
class_defs_size, class_defs_off = struct.unpack_from('<II', d, 0x60)

def uleb(off):
    r = 0; s = 0
    while True:
        b = d[off]; off += 1
        r |= (b & 0x7f) << s
        if b < 0x80: return r, off
        s += 7

strings = [None] * string_ids_size
def S(i):
    v = strings[i]
    if v is None:
        off = struct.unpack_from('<I', d, string_ids_off + i * 4)[0]
        n, off = uleb(off)
        v = d[off:off + n].decode('utf-8', 'replace')
        strings[i] = v
    return v

types = [None] * type_ids_size
def T(i):
    v = types[i]
    if v is None:
        v = S(struct.unpack_from('<I', d, type_ids_off + i * 4)[0]); types[i] = v
    return v

def proto(i):
    shorty_idx, ret_idx, params_off = struct.unpack_from('<III', d, proto_ids_off + i * 12)
    params = []
    if params_off:
        n = struct.unpack_from('<I', d, params_off)[0]
        params = [T(struct.unpack_from('<H', d, params_off + 4 + 2 * k)[0]) for k in range(n)]
    return T(ret_idx), params

def method(i):
    cls_idx, proto_idx, name_idx = struct.unpack_from('<HHI', d, method_ids_off + i * 8)
    ret, params = proto(proto_idx)
    return T(cls_idx), S(name_idx), ret, params

classes = {}
for ci in range(class_defs_size):
    off = class_defs_off + ci * 32
    cidx, flags, sup, iface_off, src_idx, ann_off, data_off, static_off = struct.unpack_from('<IIIIIIII', d, off)
    name = T(cidx)
    methods = []; fields = []
    if data_off:
        p = data_off
        sf, p = uleb(p); inf, p = uleb(p); dm, p = uleb(p); vm, p = uleb(p)
        for kind, cnt in (('sf', sf), ('if', inf)):
            idx = 0
            for _ in range(cnt):
                diff, p = uleb(p); acc, p = uleb(p); idx += diff
                fcls, ftype, fname = struct.unpack_from('<HHI', d, field_ids_off + idx * 8)
                fields.append((kind, S(fname), T(ftype)))
        for kind, cnt in (('dm', dm), ('vm', vm)):
            idx = 0
            for _ in range(cnt):
                diff, p = uleb(p); acc, p = uleb(p); code, p = uleb(p); idx += diff
                _, mname, ret, params = method(idx)
                methods.append((kind, mname, ret, params))
    classes[name] = {'methods': methods, 'fields': fields}

out = {'objects': {}, 'records': {}, 'enums': {}}
BR = 'Lio/github/techuouo520/folia/bridge/'
for k, v in classes.items():
    if not k.startswith(BR): continue
    n = k[len(BR):-1]
    if '$' in n: continue
    if n in ('YoluBridgeInterface', 'WallBoardInterface'):
        ms = []
        for kind, mname, ret, params in v['methods']:
            if kind != 'vm' or mname in ('equals', 'hashCode', 'toString'): continue
            suspend = bool(params) and params[-1] == 'Lkotlin/coroutines/Continuation;'
            ms.append({'name': mname, 'ret': ret, 'params': params[:-1] if suspend else params, 'suspend': suspend})
        out['objects'][n] = ms
    elif n in ('BridgeError',) or n.startswith('Uniffi') or n.startswith('Ffi') or n in ('RustBuffer','NoHandle','ForeignBytes','InternalException','Disposable','UniffiCleaner'):
        continue
    else:
        # data class: getters give field types
        getters = {}
        for kind, mname, ret, params in v['methods']:
            if kind == 'vm' and mname.startswith('get') and len(mname) > 3 and not params:
                getters[mname[3].lower() + mname[4:]] = ret
        inst = [f for f in v['fields'] if f[0] == 'if']
        flds = []
        for kind, fname, ftype in inst:
            if fname.startswith(('component', 'CREATOR', '$')): continue
            flds.append({'name': fname, 'type': getters.get(fname, ftype), 'raw': ftype})
        if flds:
            is_enum = any(f[1] == '$ENTRIES' for f in v['fields'])
            if is_enum:
                out['enums'][n] = [f[1] for f in v['fields'] if f[0] == 'sf' and f[1] not in ('$ENTRIES', '$VALUES', 'Companion')]
            else:
                out['records'][n] = flds

json.dump(out, open(sys.argv[2], 'w'), ensure_ascii=False, indent=1)
print('objects:', {k: len(v) for k, v in out['objects'].items()})
print('records:', len(out['records']), 'enums:', len(out['enums']))
