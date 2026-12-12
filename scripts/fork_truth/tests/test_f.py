from fpkg import apply, Box


def test_apply():
    assert apply(lambda v: v * 3, 2) == 7


def test_box():
    assert Box(lambda v: v - 1).run(5) == 8
