'use client'

import { useEffect } from 'react'
import { useRouter } from 'next/navigation'
import Link from 'next/link'

export default function Home() {
  const router = useRouter()

  useEffect(() => {
    // Check if user is logged in
    const token = localStorage.getItem('token')
    if (token) {
      router.push('/products')
    }
  }, [router])

  return (
    <div>
      <nav className="navbar">
        <div>
          <h1>Stardust</h1>
        </div>
        <div>
          <Link href="/login">Login</Link>
          <Link href="/register">Register</Link>
        </div>
      </nav>
      <div className="container">
        <div className="card">
          <h1>Welcome to Stardust</h1>
          <p>Product Management System</p>
          <div style={{ marginTop: '2rem' }}>
            <Link href="/login" className="btn btn-primary" style={{ marginRight: '1rem' }}>
              Login
            </Link>
            <Link href="/register" className="btn btn-secondary">
              Register
            </Link>
          </div>
        </div>
      </div>
    </div>
  )
}

