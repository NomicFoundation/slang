// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function f() public {
        uint returndatasize;
        returndatasize;
        assembly {
            // https://github.com/argotorg/solidity/blob/v0.8.2/test/libsolidity/syntaxTests/inlineAssembly/returndatasize_as_variable_pre_byzantium.sol
            // A Yul call never reaches a Solidity declaration, so this still
            // calls the built-in, and `returndatasize` was introduced in Byzantium.
            returndatasize()
        }
    }
}
