const std = @import("std");

const Color = enum(i8) {
    red = 1,
    orange,
    yellow,
    green,
    blue,
    violet,

    pub fn fromLetter(l: u8) !Color {
        return switch (l) {
            'r' => Color.red,
            'o' => Color.orange,
            'y' => Color.yellow,
            'g' => Color.green,
            'b' => Color.blue,
            'v' => Color.violet,
            else => error.InvalidColor,
        };
    }
};

pub fn main(init: std.process.Init) !void {
    var colors = try readColorsFromFile(init.gpa, init.io);
    // std.debug.print("{any}\n", .{colors.items});
    defer colors.deinit(init.gpa);

    task1(colors);
    task2(colors);
}

fn sortByMaxDistance(_: void, c1: Color, c2: Color) bool {
    if (c1 == .red) {
        return true;
    }

    return std.sort.desc(i8)({}, @backingInt(c1), @backingInt(c2));
}

fn task2(colors: std.ArrayList(Color)) void {
    var travel_distance: i32 = 0;
    var current_position: Color = .red;

    std.sort.pdq(Color, colors.items, {}, sortByMaxDistance);
    // std.debug.print("{any}\n", .{colors.items});
    for (colors.items) |col| {
        const distance = calculateDistance(col, current_position);
        travel_distance += distance;
        current_position = col;
    }

    std.debug.print("total travel distance (rearranged): {d}\n", .{travel_distance});
}

fn task1(colors: std.ArrayList(Color)) void {
    var travel_distance: i32 = 0;
    var current_position: Color = .red;
    for (colors.items) |col| {
        const distance = calculateDistance(col, current_position);
        travel_distance += distance;
        current_position = col;
    }

    std.debug.print("total travel distance: {d}\n", .{travel_distance});
}

fn calculateDistance(c1: Color, c2: Color) i8 {
    var distance: i8 = @backingInt(c1) - @backingInt(c2);
    if (distance <= 0) {
        distance += 6;
    }
    return distance;
}

fn readColorsFromFile(alloc: std.mem.Allocator, io: std.Io) !std.ArrayList(Color) {
    const cwd = std.Io.Dir.cwd();
    var colors: std.ArrayList(Color) = .empty;

    const file = try cwd.openFile(io, "day2-input", .{});
    defer file.close(io);

    var buf: [1024 * 4]u8 = undefined;
    var reader_struct = file.readerStreaming(io, &buf);
    var reader = &reader_struct.interface;
    const bytes = try reader.allocRemaining(alloc, .unlimited);
    defer alloc.free(bytes);

    std.debug.print("read {d} bytes from file\n", .{bytes.len});
    // drop the EOF
    for (bytes[0 .. bytes.len - 1]) |letter| {
        // std.debug.print("letter: {c}\n", .{letter});
        try colors.append(alloc, try Color.fromLetter(letter));
    }

    return colors;
}
