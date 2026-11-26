# Paid Parking — Charging Station

WorldWideView Rust data-source package for `arcgis.e8038237c4cc.l0`.

ArcGIS FeatureServer layer 'Charging Station' from 'Paid Parking'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e8038237c4cc4786ba1406e5e3fa4e50
- Service: https://services1.arcgis.com/bj5mi85xssAepres/arcgis/rest/services/Paid_Parking/FeatureServer
- Layer: `Charging Station` (`esriGeometryPoint`)
- Owner: `tdavis_OakIsland`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
