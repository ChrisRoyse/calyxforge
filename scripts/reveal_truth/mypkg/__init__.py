def f(x):
    return x + 1

def g(x):
    if x < 0:
        raise ValueError("neg")
    return [x]
