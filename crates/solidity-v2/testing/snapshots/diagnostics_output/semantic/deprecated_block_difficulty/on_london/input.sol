// SPDX-License-Identifier: MIT
pragma solidity *;

// On a pre-Paris target the opcode still returns the proof-of-work
// difficulty, so `block.difficulty` draws no warning at any language version.
contract C {
    function f() public view returns (uint256) {
        return block.difficulty;
    }
}
