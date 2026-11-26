# Land Divisions — Twp & Range

WorldWideView Rust data-source package for `arcgis.bc706ebbc6f6.l0`.

ArcGIS FeatureServer layer 'Twp & Range' from 'Land Divisions'. Sections, Subdivisons, Mil Lots, T&R

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bc706ebbc6f641fbafe81ef4c0bfbdff
- Service: https://services5.arcgis.com/N1ybEAKiuuUIL8Mz/arcgis/rest/services/Land_Divisions/FeatureServer
- Layer: `Twp & Range` (`esriGeometryPolygon`)
- Owner: `armills_muskcogis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
