pub mod mat4 {

    use crate::Vec3;

    #[derive(Debug, PartialEq, Clone)]
    pub struct Mat4 {
        pub matrix: [[f32; 4]; 4],
    }

    impl Mat4 {
        ///
        /// The 'new()' function creates a 4x4 matrix, every value is defaulted to 0.
        ///
        pub const fn new() -> Mat4 {
            Mat4 {
                matrix: [[0.0; 4]; 4],
            }
        }
        ///
        /// The 'identity()' function created a 4x4 identity matrix. Multiplying
        /// any vector/matrix by the identity matrix returns the original vector/matrix
        ///
        pub const fn identity() -> Mat4 {
            let mut result = Mat4::new();

            let mut i = 0;
            while i < 4 {
                result.matrix[i][i] = 1.0;
                i += 1;
            }

            result
        }
        ///
        /// The 'translate()' function translates the matrix by a given vector.
        /// Multiplying any matrix/vector by a translated matrix will translate
        /// the given matrix/vector.
        ///
        pub fn translate(&self, rhs: &Vec3) -> Mat4 {
            let mut result = self.clone();

            result.matrix[0][3] += rhs.x();
            result.matrix[1][3] += rhs.y();
            result.matrix[2][3] += rhs.z();

            result
        }
        ///
        /// The 'scale()' function scales the matrix by a given vector.
        /// Every vector/matrix multiplied by a scaled matrix will scale
        /// the vector/matrix.
        ///
        pub fn scale(&self, rhs: &Vec3) -> Mat4 {
            let mut result = self.clone();

            result.matrix[0][0] *= rhs.x();
            result.matrix[1][1] *= rhs.y();
            result.matrix[2][2] *= rhs.z();

            result
        }

        ///
        /// The 'multiply()' function multiplies 2 Mat4s in order to combine
        /// the transformations between the two matrices. It does not modify
        /// the input matrices and gives life to a completely new matrix.
        ///
        /// It applies the transformations in the opposite order,
        /// if you take your scaled matrix and multiply it by a translated matrix
        /// the resulting matrix will first translate and then scale any given
        /// matrix/vector. You can think of it like functions f(g(x))
        /// in order to solve it you need to go left to right.
        ///
        pub const fn multiply(&self, rhs: &Mat4) -> Mat4 {
            // We use while loops instead of for loops because
            // it permits us to call it 'const fn multiply'
            // instead of 'fn multiply' guaranteeing compile
            // time execution when the compiler can do it.
            // With for loops it is unavalable as of right now.

            let mut result = Mat4::new();
            // For every row of the self matrix.
            let mut i = 0;
            while i < 4 {
                // We calculate the cell's value of the new matrix
                // and loop over it.
                let mut j = 0;
                while j < 4 {
                    // We calculate the result of the
                    // multiplication between row and column.
                    let mut sum = 0.0;
                    let mut k = 0;
                    while k < 4 {
                        sum += self.matrix[i][k] * rhs.matrix[k][j];
                        k += 1;
                    }
                    // We assign it to the result matrix and then go on and repeat.
                    result.matrix[i][j] = sum;
                    j += 1;
                }
                i += 1;
            }

            result
        }

        /*
           pub const fn multiply_vec3(&self, rhs: &Vec3) -> Vec3 {
               let mut result = Vec3::zero();

               let mut i = 0;
               while i < 3 {
                   let mut j = 0;
                   let mut sum = 0.0;

                   // TODO: need to multiply self.matrix[j][i] by rhs.x or rhs.y or rhs.z;
                   // Consider transforming the Vec3 class into an array and get x, y and z,
                   // by using methods like x(), y() and z() and a get(i: i32);
                   while j < 3 {
                       sum = self.matrix[j][i];
                       j += 1;
                   }

                   let translation = self.matrix[i][3];
                   match i {
                       0 => result.x = sum + translation,
                       1 => result.y = sum + translation,
                       2 => result.z = sum + translation,
                       _ => result.x += 0.0,
                   }
                   i += 1;
               }

               result
           }

        */
    }

    #[cfg(test)]
    pub mod tests {
        use super::*;
        // use std::f32;

        #[test]
        fn matrix_initialization() {
            let mat_1 = Mat4::new();
            let mat_2 = Mat4::identity();

            assert_eq!(
                mat_1,
                Mat4 {
                    matrix: [[0.0; 4]; 4]
                }
            );
            assert_eq!(
                mat_2,
                Mat4 {
                    matrix: [
                        [1.0, 0.0, 0.0, 0.0],
                        [0.0, 1.0, 0.0, 0.0],
                        [0.0, 0.0, 1.0, 0.0],
                        [0.0, 0.0, 0.0, 1.0]
                    ]
                }
            );
        }
        #[test]
        fn matrix_multiplication() {
            let a = Mat4 {
                matrix: [
                    [1.0, 0.0, 0.0, 2.0],
                    [0.0, 1.0, 0.0, 3.0],
                    [0.0, 0.0, 1.0, 4.0],
                    [0.0, 0.0, 0.0, 1.0],
                ],
            };
            let b = Mat4 {
                matrix: [
                    [2.0, 0.0, 0.0, 1.0],
                    [0.0, 3.0, 0.0, 0.0],
                    [0.0, 0.0, 4.0, -1.0],
                    [0.0, 0.0, 0.0, 1.0],
                ],
            };

            let result = a.multiply(&b);
            let different_order = b.multiply(&a);
            assert_eq!(
                result,
                Mat4 {
                    matrix: [
                        [2.0, 0.0, 0.0, 3.0],
                        [0.0, 3.0, 0.0, 3.0],
                        [0.0, 0.0, 4.0, 3.0],
                        [0.0, 0.0, 0.0, 1.0],
                    ],
                }
            );
            assert_ne!(result, different_order);
        }

        #[test]
        fn matrix_translation() {
            let matrix = Mat4::identity();
            let translate = Vec3::new(10.0, 20.0, 30.0);
            let translated_matrix_1 = matrix.translate(&translate);

            assert_eq!(
                translated_matrix_1,
                Mat4 {
                    matrix: [
                        [1.0, 0.0, 0.0, 10.0],
                        [0.0, 1.0, 0.0, 20.0],
                        [0.0, 0.0, 1.0, 30.0],
                        [0.0, 0.0, 0.0, 1.0],
                    ]
                }
            );

            let translated_matrix_2 = translated_matrix_1.translate(&translate);
            assert_eq!(
                translated_matrix_2,
                Mat4 {
                    matrix: [
                        [1.0, 0.0, 0.0, 20.0],
                        [0.0, 1.0, 0.0, 40.0],
                        [0.0, 0.0, 1.0, 60.0],
                        [0.0, 0.0, 0.0, 1.0],
                    ]
                }
            );
        }

        #[test]
        fn matrix_scaling() {
            let matrix = Mat4::identity();
            let scale = Vec3::new(2.0, 2.0, 2.0);

            let scaled_matrix = matrix.scale(&scale);

            assert_eq!(
                scaled_matrix,
                Mat4 {
                    matrix: [
                        [2.0, 0.0, 0.0, 0.0],
                        [0.0, 2.0, 0.0, 0.0],
                        [0.0, 0.0, 2.0, 0.0],
                        [0.0, 0.0, 0.0, 1.0],
                    ]
                }
            );

            let scaled_matrix_1 = scaled_matrix.scale(&scale);
            assert_eq!(
                scaled_matrix_1,
                Mat4 {
                    matrix: [
                        [4.0, 0.0, 0.0, 0.0],
                        [0.0, 4.0, 0.0, 0.0],
                        [0.0, 0.0, 4.0, 0.0],
                        [0.0, 0.0, 0.0, 1.0],
                    ]
                }
            );
        }

        /*
        #[test]
        fn matrix_rotations() {
            let mut matrix = Mat4::identity();
            let angle = f32::consts::PI;

            matrix = Mat4::translate(&matrix, &Vec3::new(1.0, 1.0, 1.0));
            matrix = Mat4::rotate_z(&matrix, angle);

            assert_eq!(matrix, Mat4 { matrix: [] })
        } */
    }
}
