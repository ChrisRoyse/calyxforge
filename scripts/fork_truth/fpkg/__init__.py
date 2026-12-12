def apply(f, x):
    return f(x) + 1


class Box:
    def __init__(self, f):
        self.f = f

    def run(self, x):
        return self.f(x) * 2


import os

HOME = os.getpid()


def stuck(f, x):
    while os.getpid() != HOME:   # never returns in a forked child
        pass
    return f(x)
