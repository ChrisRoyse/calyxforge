from fpkg import apply, Box, stuck


def test_apply():
    assert apply(lambda v: v * 3, 2) == 7


def test_box():
    assert Box(lambda v: v - 1).run(5) == 8


def test_stuck():
    for i in range(10):
        assert stuck(lambda v: v, i) == i
