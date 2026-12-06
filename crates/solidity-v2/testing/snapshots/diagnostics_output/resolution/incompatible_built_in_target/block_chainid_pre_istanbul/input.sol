// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function j() public view returns (uint) {
        // https://github.com/argotorg/solidity/blob/v0.8.0/test/libsolidity/syntaxTests/types/magic_block.sol
        // `block.chainid` was introduced in Istanbul.
        return block.chainid;
    }
}
