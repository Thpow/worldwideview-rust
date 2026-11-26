# Airspace (DEMO) — Airspace

WorldWideView Rust data-source package for `arcgis.a044dd8afb3a.l0`.

ArcGIS FeatureServer layer 'Airspace' from 'Airspace (DEMO)'. A defined three dimensional region of space relevant to air traffic.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a044dd8afb3a46a0a49d0b9ec66cad55
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/Airspace/FeatureServer
- Layer: `Airspace` (`esriGeometryPolygon`)
- Owner: `hgauss_faa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
