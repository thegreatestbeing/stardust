'use client'

import { useState, useEffect } from 'react'
import { useRouter } from 'next/navigation'
import Link from 'next/link'
import { productsAPI, Product } from '@/lib/api'

export default function ProductsPage() {
  const router = useRouter()
  const [products, setProducts] = useState<Product[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState('')
  const [page, setPage] = useState(1)
  const [total, setTotal] = useState(0)
  const [showForm, setShowForm] = useState(false)
  const [editingProduct, setEditingProduct] = useState<Product | null>(null)
  const [formData, setFormData] = useState({
    name: '',
    description: '',
    price: '',
    quantity: '',
    sku: '',
  })

  useEffect(() => {
    const token = localStorage.getItem('token')
    if (!token) {
      router.push('/login')
      return
    }
    loadProducts()
  }, [page, router])

  const loadProducts = async () => {
    try {
      setLoading(true)
      const response = await productsAPI.list(page, 10)
      setProducts(response.products || [])
      setTotal(response.total || 0)
    } catch (err: any) {
      setError(err.response?.data?.error || 'Failed to load products')
    } finally {
      setLoading(false)
    }
  }

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    try {
      if (editingProduct) {
        await productsAPI.update(editingProduct.id, {
          name: formData.name,
          description: formData.description,
          price: parseFloat(formData.price),
          quantity: parseInt(formData.quantity),
          sku: formData.sku,
        })
      } else {
        await productsAPI.create({
          name: formData.name,
          description: formData.description,
          price: parseFloat(formData.price),
          quantity: parseInt(formData.quantity),
          sku: formData.sku,
        })
      }
      setShowForm(false)
      setEditingProduct(null)
      setFormData({ name: '', description: '', price: '', quantity: '', sku: '' })
      loadProducts()
    } catch (err: any) {
      setError(err.response?.data?.error || 'Failed to save product')
    }
  }

  const handleEdit = (product: Product) => {
    setEditingProduct(product)
    setFormData({
      name: product.name,
      description: product.description,
      price: product.price.toString(),
      quantity: product.quantity.toString(),
      sku: product.sku,
    })
    setShowForm(true)
  }

  const handleDelete = async (id: string) => {
    if (!confirm('Are you sure you want to delete this product?')) return
    try {
      await productsAPI.delete(id)
      loadProducts()
    } catch (err: any) {
      setError(err.response?.data?.error || 'Failed to delete product')
    }
  }

  const handleGenerateBarcode = async (id: string) => {
    try {
      const response = await productsAPI.generateBarcode(id)
      // Open barcode image in new window
      const newWindow = window.open()
      if (newWindow) {
        newWindow.document.write(`<img src="${response.barcode_image}" alt="Barcode" />`)
      }
    } catch (err: any) {
      setError(err.response?.data?.error || 'Failed to generate barcode')
    }
  }

  const handleLogout = () => {
    localStorage.removeItem('token')
    localStorage.removeItem('refresh_token')
    localStorage.removeItem('user')
    router.push('/login')
  }

  const user = typeof window !== 'undefined' ? JSON.parse(localStorage.getItem('user') || '{}') : {}

  return (
    <div>
      <nav className="navbar">
        <div>
          <h1>Stardust</h1>
        </div>
        <div>
          <span style={{ marginRight: '1rem' }}>Welcome, {user.username || 'User'}</span>
          <Link href="/">Home</Link>
          <button onClick={handleLogout} className="btn btn-secondary" style={{ marginLeft: '1rem' }}>
            Logout
          </button>
        </div>
      </nav>
      <div className="container">
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '1rem' }}>
          <h1>Products</h1>
          <button onClick={() => { setShowForm(true); setEditingProduct(null); setFormData({ name: '', description: '', price: '', quantity: '', sku: '' }) }} className="btn btn-primary">
            Add Product
          </button>
        </div>

        {error && <div className="error">{error}</div>}

        {showForm && (
          <div className="card">
            <h2>{editingProduct ? 'Edit Product' : 'Add Product'}</h2>
            <form onSubmit={handleSubmit}>
              <div className="form-group">
                <label>Name</label>
                <input
                  type="text"
                  value={formData.name}
                  onChange={(e) => setFormData({ ...formData, name: e.target.value })}
                  required
                />
              </div>
              <div className="form-group">
                <label>Description</label>
                <textarea
                  value={formData.description}
                  onChange={(e) => setFormData({ ...formData, description: e.target.value })}
                  required
                />
              </div>
              <div className="form-group">
                <label>Price</label>
                <input
                  type="number"
                  step="0.01"
                  value={formData.price}
                  onChange={(e) => setFormData({ ...formData, price: e.target.value })}
                  required
                />
              </div>
              <div className="form-group">
                <label>Quantity</label>
                <input
                  type="number"
                  value={formData.quantity}
                  onChange={(e) => setFormData({ ...formData, quantity: e.target.value })}
                  required
                />
              </div>
              <div className="form-group">
                <label>SKU</label>
                <input
                  type="text"
                  value={formData.sku}
                  onChange={(e) => setFormData({ ...formData, sku: e.target.value })}
                  required
                />
              </div>
              <button type="submit" className="btn btn-primary">Save</button>
              <button type="button" onClick={() => { setShowForm(false); setEditingProduct(null) }} className="btn btn-secondary" style={{ marginLeft: '0.5rem' }}>
                Cancel
              </button>
            </form>
          </div>
        )}

        {loading ? (
          <div>Loading...</div>
        ) : (
          <>
            <div className="card">
              <table className="table">
                <thead>
                  <tr>
                    <th>Name</th>
                    <th>SKU</th>
                    <th>Price</th>
                    <th>Quantity</th>
                    <th>Actions</th>
                  </tr>
                </thead>
                <tbody>
                  {products.map((product) => (
                    <tr key={product.id}>
                      <td>{product.name}</td>
                      <td>{product.sku}</td>
                      <td>${product.price.toFixed(2)}</td>
                      <td>{product.quantity}</td>
                      <td>
                        <button onClick={() => handleEdit(product)} className="btn btn-secondary" style={{ marginRight: '0.5rem' }}>
                          Edit
                        </button>
                        <button onClick={() => handleDelete(product.id)} className="btn btn-danger" style={{ marginRight: '0.5rem' }}>
                          Delete
                        </button>
                        <button onClick={() => handleGenerateBarcode(product.id)} className="btn btn-primary">
                          Barcode
                        </button>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
            <div style={{ marginTop: '1rem', display: 'flex', justifyContent: 'space-between' }}>
              <button
                onClick={() => setPage(page - 1)}
                disabled={page === 1}
                className="btn btn-secondary"
              >
                Previous
              </button>
              <span>Page {page} of {Math.ceil(total / 10)}</span>
              <button
                onClick={() => setPage(page + 1)}
                disabled={page >= Math.ceil(total / 10)}
                className="btn btn-secondary"
              >
                Next
              </button>
            </div>
          </>
        )}
      </div>
    </div>
  )
}

