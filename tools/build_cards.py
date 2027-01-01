"""Build cards/cards.json from PokemonTCG/pokemon-tcg-data, the deck lists and cards/extra.txt.

usage: python3 -I tools/build_cards.py <pokemon-tcg-data dir> <decks.json>
Only printed facts are written. Effects live in engine/src/effects.rs.
"""
import json, os, re, sys
src, decks = sys.argv[1:3]
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENERGY = dict(zip(range(9, 17), "Grass Fire Water Lightning Psychic Fighting Darkness Metal".split()))
sets = {}
for s in json.load(open(f"{src}/sets/en.json")):
    if s.get("ptcgoCode") and s["releaseDate"] >= "2023/03/01":
        sets.setdefault(s["ptcgoCode"], s["id"])
cache, out = {}, {}
extra = [dict(set=w[-2], number=w[-1]) for w in map(str.split, open(f"{root}/cards/extra.txt")) if w]
for d in json.load(open(decks)) + [dict(cards=extra)]:
    for c in d["cards"]:
        code, num = c["set"], str(c["number"])
        key = f"{code}-{num}"
        if key in out:
            continue
        if code == "MEE":
            t = ENERGY[int(num)]
            out[key] = dict(key=key, name=f"{t} Energy", kind="energy", basic=True, types=[t], text="",
                            img=f"https://images.pokemontcg.io/sve/{num}.png")
            continue
        if code not in cache:
            cache[code] = {x["number"]: x for x in json.load(open(f"{src}/cards/en/{sets[code]}.json"))}
        x = cache[code][num]
        st = x["subtypes"]
        o = dict(key=key, name=x["name"], img=x["images"]["large"], mark=x.get("regulationMark"))
        if x["supertype"] == "Pokémon":
            stage = next(s for s in ("Basic", "Stage 1", "Stage 2") if s in st)
            o.update(kind="pokemon", stage=["Basic", "Stage 1", "Stage 2"].index(stage), hp=int(x["hp"]),
                     types=x["types"], retreat=x.get("convertedRetreatCost", 0), evolvesFrom=x.get("evolvesFrom"),
                     weakness=next((w["type"] for w in x.get("weaknesses", [])), None),
                     resistance=next((w["type"] for w in x.get("resistances", [])), None),
                     ex="ex" in st, mega="MEGA" in st, tera="Tera" in st,
                     attacks=[dict(name=a["name"], cost=[c for c in a["cost"] if c != "Free"],
                                   damage=int(re.sub(r"\D", "", a.get("damage") or "") or 0),
                                   shown=a.get("damage") or "", text=a.get("text") or "") for a in x.get("attacks", [])],
                     ability=next((dict(name=a["name"], text=a["text"]) for a in x.get("abilities", [])), None))
        else:
            rules = [r for r in x.get("rules", []) if not re.match(
                r"(You may play only 1 (Supporter|Stadium)|You may play any number of Item|You may attach any number of Pokémon Tools|You can't have more than 1 ACE|ACE SPEC:)", r)]
            kind = ("energy" if x["supertype"] == "Energy" else "supporter" if "Supporter" in st else
                    "stadium" if "Stadium" in st else "tool" if "Pokémon Tool" in st else "item")
            o.update(kind=kind, ace="ACE SPEC" in st, text=re.sub(r"\s+", " ", " ".join(rules)).strip())
            if kind == "energy":
                m = re.search(r"provides (\w+) Energy", o["text"])
                o.update(basic=False, types=[m[1]])
        out[key] = o
json.dump(sorted(out.values(), key=lambda c: c["key"]), open(f"{root}/cards/cards.json", "w"), indent=1, ensure_ascii=False)
lists = [{k: v for k, v in d.items() if k != "player"} for d in json.load(open(decks))]
json.dump(lists, open(f"{root}/decks/decks.json", "w"), indent=1, ensure_ascii=False)
print(len(out), "cards")
