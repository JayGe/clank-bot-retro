import json


class Memory:
    """What Clank knows, kept on this computer and shared by whichever AI is answering."""

    def __init__(self, path, longest=40):
        self.path, self.longest = path, longest

    def read(self):
        saved = json.loads(self.path.read_text()) if self.path.exists() else {}
        return {"facts": saved, "turns": []} if isinstance(saved, list) else {"facts": [], "turns": [], **saved}

    def write(self, **changes):
        self.path.parent.mkdir(parents=True, exist_ok=True)
        fresh = self.path.with_suffix(".new")
        fresh.touch(mode=0o600)
        fresh.write_text(json.dumps({**self.read(), **changes}, indent=2))
        fresh.replace(self.path)

    def facts(self):
        return self.read()["facts"]

    def add(self, fact):
        facts = self.facts()
        if fact not in facts:
            self.write(facts=[*facts, fact][-100:])

    def turns(self):
        return self.read()["turns"]

    def keep(self, turns):
        self.write(turns=turns[-self.longest :])
