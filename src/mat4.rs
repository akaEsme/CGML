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
        /// The 'rotated_x()' function returns a matrix that if multiplied
        /// by another vector/matrix will rotate the other vector/matrix
        /// by a certain angle around the x axis.
        ///
        pub fn rotated_x(angle: f32) -> Mat4 {
            let sin = angle.sin();
            let cos = angle.cos();

            Mat4 {
                matrix: [
                    [1.0, 0.0, 0.0, 0.0],
                    [0.0, cos, -sin, 0.0],
                    [0.0, sin, cos, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                ],
            }
        }
        ///
        /// The 'rotated_y()' function returns a matrix that if multiplied
        /// by another vector/matrix will rotate the other vector/matrix
        /// by a certain angle around the y axis.
        ///
        pub fn rotated_y(angle: f32) -> Mat4 {
            let sin = angle.sin();
            let cos = angle.cos();

            Mat4 {
                matrix: [
                    [cos, 0.0, sin, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [-sin, 0.0, cos, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                ],
            }
        }
        ///
        /// The 'rotated_z()' function returns a matrix that if multiplied
        /// by another vector/matrix will rotate the other vector/matrix
        /// by a certain angle around the z axis.
        ///
        pub fn rotated_z(angle: f32) -> Mat4 {
            let sin = angle.sin();
            let cos = angle.cos();

            Mat4 {
                matrix: [
                    [cos, -sin, 0.0, 0.0],
                    [sin, cos, 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                ],
            }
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

        ///
        /// The 'multiply_vec3()' function multiplies a Vec3 by a Mat4
        /// the Vec3 is treated as a vector with 4 components
        /// (x, y, z, 1.0) so that translations of the last column
        /// of the 4x4 matrix are applied.
        ///
        /// In practice, it will apply every scaling, angle and translation
        /// that the matrix contains to the Vec3 and returns a new Vec3.
        ///
        /// It does NOT change the input matrix and the input vector.
        /// It does NOT multiply the Mat4 by the Vec3 because a 4x4 matrix
        /// multiplied by a 1x4 matrix (our vector) is not possible,
        /// it multiplies the 1x4 matrix (our vector) by the 4x4 matrix.
        ///
        /// It's a helper function because in linear algebra it wouldn't be possible
        /// to multiply a 4x4 matrix with a 1x3 matrix (our vector) but this function
        /// is both easier to use as you won't need to convert a 1x3 matrix (your vector)
        /// into a 1x4 matrix (a Vec4) and it's a more optimized version as the
        /// translation is just a sum rather than a series of multiplications.
        ///
        pub const fn multiply_vec3(&self, rhs: &Vec3) -> Vec3 {
            let mut result_values = [0.0; 3];
            let rhs_values = rhs.get_array();
            let mut i = 0;

            while i < 3 {
                let mut j = 0;

                while j < 3 {
                    result_values[i] += rhs_values[j] * self.matrix[j][i];
                    j += 1;
                }

                result_values[i] += self.matrix[i][3];

                i += 1;
            }

            let result = Vec3::new(result_values[0], result_values[1], result_values[2]);
            result
        }
    }

    #[cfg(test)]
    pub mod tests {
        use core::f32;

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

        #[test]
        fn multiply_vec3() {
            let vec_1 = Vec3::new(10.0, 10.0, 10.0);
            let identity_matrix = Mat4::identity();

            let vec_identity_1 = identity_matrix.multiply_vec3(&vec_1);
            assert_eq!(vec_identity_1, [10.0, 10.0, 10.0].into());
        }

        #[test]
        fn rotate_matrix_x() {
            let identity_matrix = Mat4::identity();
            let rotated_x_90 = Mat4::rotated_x(f32::consts::FRAC_PI_2);

            let rotated_identity_matrix = Mat4::multiply(&identity_matrix, &rotated_x_90);

            // cos(pi / 2) is actually a number that gets very close to 0 apparently
            // so we compare it and the difference between it and 1.0 should be very
            // small
            assert_eq!(rotated_identity_matrix.matrix[0][0], 1.0);
            assert!((rotated_identity_matrix.matrix[1][1].abs() - 1.0) <= 1e-6);
            assert_eq!(rotated_identity_matrix.matrix[1][2], -1.0);
            assert_eq!(rotated_identity_matrix.matrix[2][1], 1.0);
            assert!((rotated_identity_matrix.matrix[2][2].abs() - 1.0) <= 1e-6);
        }
        #[test]
        fn rotate_matrix_z_then_y() {
            let mat_1 = Mat4::identity();
            let rot_z = Mat4::rotated_z(f32::consts::FRAC_PI_2);
            let rot_y = Mat4::rotated_y(f32::consts::FRAC_PI_2);

            let rotated_matrix = mat_1.multiply(&rot_z).multiply(&rot_y);

            assert!((rotated_matrix.matrix[0][1] - (-1.0)).abs() <= 1e-6);
            assert!((rotated_matrix.matrix[1][2] - 1.0).abs() <= 1e-6);
            assert!((rotated_matrix.matrix[2][0] - (-1.0)).abs() <= 1e-6);
        }
        #[test]
        fn rotate_matrix_negative_z() {
            let mat_1 = Mat4 {
                matrix: [
                    [0.0, 0.0, 1.0, 0.0],
                    [1.0, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [0.0, 0.0, 0.0, 0.0],
                ],
            };
            let rotated_z = Mat4::rotated_z(-(f32::consts::FRAC_PI_2));
            let rotated_matrix = rotated_z.multiply(&mat_1);

            assert!(rotated_matrix.matrix[0][2].abs() - 1.0 <= 1e-6);
            assert!(rotated_matrix.matrix[1][1].abs() - 1.0 <= 1e-6);
            assert_eq!(rotated_matrix.matrix[1][2], -1.0);
        }
    }
}
