// SPDX-License-Identifier: MIT
pragma solidity *;

// `block.prevrandao` requires 0.8.18: before that the member does not exist and
// `solc` reports a genuine error. From 0.8.18 on it is accepted even on a
// pre-Paris target, where it reads the difficulty instead: `solc` warns (9432),
// and slang warns the same way.
contract C {
    function f() public view returns (uint256) {
        return block.prevrandao;
    }
}
