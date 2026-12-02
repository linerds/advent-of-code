const std = @import("std");

pub fn main(init: std.process.Init) !void {
    var nums = try readNumsFromFile(init.gpa, init.io);
    defer nums.deinit(init.gpa);

    var numbers_frequencies: std.AutoArrayHashMapUnmanaged(i16, i16) = .empty;
    defer numbers_frequencies.deinit(init.gpa);

    // add numbers to hashmap
    for (nums.items) |n| {
        const res = try numbers_frequencies.getOrPutValue(init.gpa, n, 1);
        if (res.found_existing) {
            numbers_frequencies.putAssumeCapacity(n, numbers_frequencies.get(n).? + 1);
        }
    }

    // remove all unused entries (where count = 0)
    var itr = numbers_frequencies.iterator();
    while (itr.next()) |kv| {
        if (kv.value_ptr.* == 0) {
            _ = numbers_frequencies.swapRemove(kv.key_ptr.*);
        }
    }

    // sort by values
    const ByValue = struct {
        values: []const i16,
        pub fn lessThan(ctx: @This(), a: usize, b: usize) bool {
            return ctx.values[a] < ctx.values[b];
        }
    };
    numbers_frequencies.sortUnstable(ByValue{ .values = numbers_frequencies.values() });

    var answer1: i32 = 1;
    var answer2: i32 = 1;

    // calculate answers
    for (0..3) |i| {
        const max = numbers_frequencies.entries.get(numbers_frequencies.entries.len - i - 1).key;
        std.debug.print("multiplying answer1 ({d}) by {d}, = {d}\n", .{ answer1, max, answer1 * max });
        answer1 *= max;

        const min = numbers_frequencies.entries.get(i).key;
        std.debug.print("multiplying answer2 ({d}) by {d}, = {d}\n", .{ answer2, min, answer2 * min });
        answer2 *= min;
    }

    std.debug.print("answer1: {d}; answer2: {d}\n", .{answer1, answer2});
}

// some zig stuff
fn readNumsFromFile(alloc: std.mem.Allocator, io: std.Io) !std.ArrayList(i16) {
    const cwd = std.Io.Dir.cwd();
    var nums: std.ArrayList(i16) = .empty;

    const file = try cwd.openFile(io, "day1-input", .{});
    defer file.close(io);

    var buf: [1024 * 4]u8 = undefined;
    var reader_struct = file.readerStreaming(io, &buf);
    var reader = &reader_struct.interface;
    const bytes = try reader.allocRemaining(alloc, .unlimited);
    defer alloc.free(bytes);

    std.debug.print("read {d} bytes from file\n", .{bytes.len});
    var split_iter = std.mem.splitScalar(u8, bytes, '\n');
    while (split_iter.next()) |num| {
        const num_trimmed = std.mem.trim(u8, num, &std.ascii.whitespace);
        if (std.mem.eql(u8, num, "")) {
            continue;
        }
        const num_int = try std.fmt.parseInt(i16, num_trimmed, 10);
        try nums.append(alloc, num_int);
    }

    return nums;
}
