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
            'r' => .red,
            'o' => .orange,
            'y' => .yellow,
            'g' => .green,
            'b' => .blue,
            'v' => .violet,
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

fn isPointFurthest(_: void, c1: Color, c2: Color) bool {
    if (c1 == .red) {
        return true;
    }

    return std.sort.desc(i8)({}, @backingInt(c1), @backingInt(c2));
}

fn calculateTravelDistance(colors: std.ArrayList(Color)) i32 {
    var travel_distance: i32 = 0;
    var current_position: Color = .red;

    for (colors.items) |col| {
        const distance = calculateDistanceBetweenPoints(col, current_position);
        travel_distance += distance;
        current_position = col;
    }
}

fn task2(colors: std.ArrayList(Color)) void {
    // sort. first - reds, as we start from red = the farthest point can only be red.
    // then, in reverse order (farthest first). and do the same walk as in task 1.
    std.sort.pdq(Color, colors.items, {}, isPointFurthest);

    const travel_distance = calculateTravelDistance(colors);

    std.debug.print("total travel distance (rearranged): {d}\n", .{travel_distance});
}

fn task1(colors: std.ArrayList(Color)) void {
    const travel_distance = calculateTravelDistance(colors);

    std.debug.print("total travel distance: {d}\n", .{travel_distance});
}

fn calculateDistanceBetweenPoints(c1: Color, c2: Color) i8 {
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
