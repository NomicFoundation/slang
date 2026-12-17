// SPDX-License-Identifier: MIT
pragma solidity *;

contract C {
    mapping(string => uint256) public x;

    function run(function(string memory) external view returns (uint256)[2] memory fns) internal {}
    function run(function(string memory) external view returns (uint256)[3] memory fns) internal {}

    function a(string calldata key) external view returns (uint256) {
        return x[key];
    }

    function f() public {
        run([this.a, this.x]);
    }
}
