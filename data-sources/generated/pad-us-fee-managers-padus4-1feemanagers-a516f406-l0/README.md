# PAD-US Fee Managers — PADUS4 1 Fee Managers

WorldWideView Rust data-source package for `arcgis.a516f406610b.l0`.

ArcGIS FeatureServer layer 'PADUS4_1FeeManagers' from 'PAD-US Fee Managers'. USGS Protected Areas Database of the United States (PAD-US) Fee Manager - Service providing manager or administrative agency names standardized nationally. Use for categorization by manager name, with detailed federal managers and generic state/local/other managers. Where available this layer includes fee simple parcels from the Fee feature class p

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a516f406610b42d8a755c25665324201
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/Fee_Managers_PADUS/FeatureServer
- Layer: `PADUS4_1FeeManagers` (`esriGeometryPolygon`)
- Owner: `mcroft@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
