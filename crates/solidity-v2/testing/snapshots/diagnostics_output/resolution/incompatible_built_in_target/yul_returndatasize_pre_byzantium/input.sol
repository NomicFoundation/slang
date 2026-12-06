// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function f() pure external {
        assembly {
            // https://github.com/argotorg/solidity/blob/v0.8.0/test/libsolidity/syntaxTests/inlineAssembly/evm_byzantium_on_homestead.sol
            // `returndatasize` was introduced in Byzantium.
            returndatasize()
        }
    }
}
