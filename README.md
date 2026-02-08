## 1) Purpose
This repository is used to demonstrate centralized, yet distributed response handling in axum apps



## 2) What are the issues being faced
Centralized error handling often introduces coupling of errors in a single handler function and centralized switch/match case

The whole structure grows into really big mess with new changes and errors constantly being added



## 3) Solution
Instead of throwing errors from the application, gathering them in a single place and then performing some logic on it

We can completely decouple the errors into their own structs, All things required to handle an error is contained in the implementation of the error that is being thrown

The centralized response handler only invokes a same single method on the entity (error or success)

The centralized error handler can only invokes `get_axum_response` on either the error or the success response

The function is defined on all errors and success structs defined in a trait. 

We get `status_code`, `body` & `headers` from this method which can be used directly in the `IntoResponse` implementation



## 4) What issues does this solve
Growing Errors does not mean a growing function or a match catch.

All Errors are not thrown in a single place, which improves readability
 
Custom error handling for specific cases becomes extremely easy because you only modify the specific error/success response you want directly without affecting other cases

Less git conflicts due to files being separated

Modularity of errors, Errors can be efficiently moved into dedicated crates and can be extended into other crates as well in case you're using `cargo workspaces`
