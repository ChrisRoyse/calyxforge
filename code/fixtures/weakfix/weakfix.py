"""Negative-probe fixture: `untested` is never exercised by the suite."""


def tested(a, b):
    total = a * b
    return total


def untested(a, b):
    total = a - b
    return total
