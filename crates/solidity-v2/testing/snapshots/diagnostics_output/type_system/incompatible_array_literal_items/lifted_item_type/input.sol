// SPDX-License-Identifier: MIT
pragma solidity *;

// The nearest accepted input. `1000` does not fit `uint8`, but `uint8` converts
// to the `uint16` that holds it, so the array holds `uint16`.

contract C {
    function f() public pure returns (uint16[2] memory) {
        return [uint8(1), 1000];
    }
}
