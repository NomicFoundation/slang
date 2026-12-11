// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function f() public pure {
        uint returndatasize;
        returndatasize;
        assembly {
            // https://github.com/argotorg/solidity/blob/v0.8.2/test/libsolidity/syntaxTests/inlineAssembly/returndatasize_as_variable_call_post_byzantium.sol.sol
            // Where the built-in is available, the call still reaches it rather than the Solidity variable.
            let x := returndatasize()
        }
    }
}
