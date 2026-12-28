import secrets
import threading

import httpx


class Bots:
    """Sends spoken jobs to Grok Bots and matches each answer to the job that asked for it."""

    def __init__(self, links):
        self.links = dict(links)
        self.waiting = {}
        self.lock = threading.Lock()

    def names(self):
        return list(self.links)

    def send(self, name, task):
        if not self.links:
            return "But no Grok Bot is connected yet, so I couldn't send it."
        name = name.lower() if name.lower() in self.links else self.names()[0]
        url, key = self.links[name]
        if not url.startswith("https://"):
            return f"But the web address for {name} isn't a safe one."
        job = secrets.token_hex(4)
        with self.lock:
            self.waiting[job] = name
        body = {
            "job": job,
            "task": task,
            "how_to_answer": f"When finished, call the Clank tool answer_job with job {job} and a spoken "
            "answer of at most three short sentences. If you need approval, say so in that answer.",
        }
        try:
            sent = httpx.post(url, headers={"Authorization": f"Bearer {key}"}, json=body, timeout=20)
            problem = "" if sent.status_code == 200 else f"But {name} didn't accept it."
        except httpx.HTTPError:
            problem = f"But I couldn't reach {name}."
        if problem:
            self.finish(job)
        return problem

    def finish(self, job):
        with self.lock:
            return self.waiting.pop(job, None)

    def busy(self):
        with self.lock:
            return sorted(set(self.waiting.values()))
