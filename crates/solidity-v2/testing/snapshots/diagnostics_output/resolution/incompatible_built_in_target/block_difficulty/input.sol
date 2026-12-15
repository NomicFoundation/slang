// SPDX-License-Identifier: MIT
pragma solidity *;

// `block.difficulty` is available in every language version and on every EVM
// target. From Paris onwards the underlying opcode was renamed to `prevrandao`,
// but `solc` only *warns* about this (8417) and still accepts the input. From
// 0.8.18, the first version whose default target is Paris, slang warns the
// same way.
contract C {
    function f() public view returns (uint256) {
        return block.difficulty;
    }
}
