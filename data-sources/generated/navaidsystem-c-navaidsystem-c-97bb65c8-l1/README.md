# Navaid System C

WorldWideView Rust data-source package for `arcgis.97bb65c88ca1.l1`.

ArcGIS FeatureServer layer 'NavaidSystem_C' from 'NavaidSystem_C'. The purpose of this feature class is to support aviation charting requirements for this type of geospatial vector data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=97bb65c88ca14de69f1750beb06c2342
- Service: https://services5.arcgis.com/62o2qANhRqripAuB/arcgis/rest/services/NavaidSystem_C/FeatureServer
- Layer: `NavaidSystem_C` (`esriGeometryPoint`)
- Owner: `mseybert_aviation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
