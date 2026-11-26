# Mid Ocean Ridge - Ocean Features

WorldWideView Rust data-source package for `arcgis.5ba99a66de99.l0`.

ArcGIS FeatureServer layer 'Ocean Features' from 'Mid Ocean Ridge - Ocean Features - Copy'. Small scale ocean landforms that highlight continental shelves and continental slopes, trenches, mid oceanic ridges, and abyssal plains. Digitized from Esri's ocean's base map with assistance from Esri's elevation/bathymetry application template.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5ba99a66de9945f795d16cc7b8b704c1
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/OceanFeatures/FeatureServer
- Layer: `Ocean Features` (`esriGeometryPolygon`)
- Owner: `TKSS_MOEetd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
