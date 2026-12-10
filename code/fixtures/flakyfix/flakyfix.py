"""Negative-probe fixture: its test suite is non-deterministic on purpose."""
import os


def coin():
    return os.urandom(1)[0] % 2


def stable_add(a, b):
    total = a + b
    return total
