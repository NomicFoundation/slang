// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function f() public {
        // https://github.com/argotorg/solidity/blob/v0.8.0/test/libsolidity/syntaxTests/functionCalls/staticcall_on_homestead.sol
        // `<address>.staticcall` was introduced in Byzantium.
        (bool success, ) = address(10).staticcall{gas: 3}("");
        success;
    }
}
