`timescale 1ns / 1ps

module next_piece_fixture (
    inout wire[55:0] io
);
    wire clk = io[48];
    wire reset_n = io[49];

    assign io[55:52] = 4'b0111;

    next_piece next_piece_inst(
        .clk(clk),
        .reset_n(reset_n),

        .gen(io[0]),

        .read_index(io[2:1]),
        .cell_x(io[4:3]),
        .cell_y(io[5]),

        .type(io[8:6]),

        .debug_lfsr_buffer(io[44:29]),
        .debug_spawn_count(io[47:45])
    );

endmodule
