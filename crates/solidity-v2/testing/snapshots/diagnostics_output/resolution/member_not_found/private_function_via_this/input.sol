// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    function private_function() private pure {}

    function public_function() public pure {}

    function missing() public view {
        // A private function is not externally visible.
        this.private_function();
    }

    function present() public view {
        this.public_function();
    }
}
