import { BrowserRouter as Router, Routes, Route, Navigate } from "react-router-dom";
import { AuthContext } from "./contexts/AuthContext";
import React from "react";
import Home from "./Pages/Home";
import Catalog from "./Pages/Catalog";
import Cart from "./Pages/Cart";
import Checkout from "./Pages/Checkout";
import Navbar from "./components/Navbar";
import Footer from "./components/Footer";
import Login from "./Pages/Login";
import Resgistration from "./Pages/registration";
import AdminPage from "./Pages/AdminPage";

export default function App() {
  const { role } = React.useContext(AuthContext);
  return (
      <div className="min-h-screen flex flex-col w-full">
        <Navbar/>
        <main className="flex-grow w-full">
          <Routes>
            <Route path = "/" element={<Home />}/>
            <Route path = "/catalog" element={<Catalog />}/>
            <Route path = "/cart" element={<Cart />}/>
            <Route path = "/checkout" element={<Checkout />}/>
            <Route 
              path="/register" 
              element={<Resgistration />  } 
            />
            <Route path = "/login" element={<Login/>}/>
            <Route 
              path="/admin" 
              element={ role === "admin" ? <AdminPage/> : <Navigate to="/catalog" replace />} />
          </Routes>
        </main>
        <Footer/>
      </div>
  );
}