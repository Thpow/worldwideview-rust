# Electricity Transmission Lines (Sarwacma)

WorldWideView Rust data-source package for `arcgis.838f5e0c310c.l10`.

ArcGIS FeatureServer layer 'Electricity Transmission Lines' from 'Electricity Transmission Lines'. Detailed geographic data on electricity transmission lines across Africa, including line status, voltage, and length for regional energy planning and management.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=838f5e0c310c4746a900966eeb32ef46
- Service: https://services6.arcgis.com/51aQy023ujgDxMNx/arcgis/rest/services/Electricity_Transmission_Lines/FeatureServer
- Layer: `Electricity Transmission Lines` (`esriGeometryPolyline`)
- Owner: `SARWACMA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
