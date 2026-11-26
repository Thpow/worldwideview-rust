# Addressing Grid Reference for King County — KC Addressing Grid

WorldWideView Rust data-source package for `arcgis.59d3479d5ae6.l0`.

ArcGIS FeatureServer layer 'KC Addressing Grid' from 'Addressing Grid Reference for King County'. Used as a refference when assigning street names and new addresses in unincorporated King County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=59d3479d5ae643f185d57cfd74f10660
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/KCADDRGRID_LINE_434/FeatureServer
- Layer: `KC Addressing Grid` (`esriGeometryPolyline`)
- Owner: `KingCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
