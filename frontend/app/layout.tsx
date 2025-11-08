import type { Metadata } from 'next'
import './globals.css'

export const metadata: Metadata = {
  title: 'Stardust - Product Management',
  description: 'Product management system with authentication',
}

export default function RootLayout({
  children,
}: {
  children: React.ReactNode
}) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  )
}

