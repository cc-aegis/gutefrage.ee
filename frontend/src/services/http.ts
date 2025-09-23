import axios from 'axios'

export default axios.create({
  baseURL: 'http://localhost:8000', // hardcode for now
  params: {
    // API params go here
  },
})
