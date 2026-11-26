# PAD-US 3.0 Fee Manager — Protected Areas Database of the United States (PAD-US)

WorldWideView Rust data-source package for `arcgis.0739a72a6224.l0`.

ArcGIS FeatureServer layer 'Protected Areas Database of the United States (PAD-US) v3.0' from 'PAD-US 3.0 Fee Manager'. PAD-US 3.0 Fee Manager - Manager or administrative agency names standardized nationally. Use for categorization by manager name, with detailed federal managers and generic state/local/other managers. Where available this layer includes fee simple parcels from the Fee feature class plus DOD and Tribal areas from the Proclamation feature class.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0739a72a622443c98253d766c5416fc5
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/Fee_Manager/FeatureServer
- Layer: `Protected Areas Database of the United States (PAD-US) v3.0` (`esriGeometryPolygon`)
- Owner: `sboyer@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
