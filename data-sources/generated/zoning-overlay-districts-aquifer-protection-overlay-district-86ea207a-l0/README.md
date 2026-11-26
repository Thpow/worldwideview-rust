# Zoning Overlay Districts — Aquifer Protection Overlay District

WorldWideView Rust data-source package for `arcgis.86ea207ab9a3.l0`.

ArcGIS FeatureServer layer 'Aquifer Protection Overlay District' from 'Zoning Overlay Districts'. The purpose of this data is to map the boundary of the types of zoning overlay districts defined in the Town of Easton Zoning By-Law.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=86ea207ab9a34156a77be776fd6ff5a9
- Service: https://services2.arcgis.com/G6TP4SnXQoFs2r0T/arcgis/rest/services/ZoningOverlayDistricts/FeatureServer
- Layer: `Aquifer Protection Overlay District` (`esriGeometryPolygon`)
- Owner: `EastonGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
