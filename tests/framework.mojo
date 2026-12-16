from std.python import Python

def main() raises:
    var ui = Python.import_module("rfarea")
    print(ui.render_text("東京<&>"))
    print(ui.grid_cell(6, 30, 7))
    print(ui.grid_cell(7, 0, 7))
    print(ui.grid_cell(0, 4294967296, 7))
