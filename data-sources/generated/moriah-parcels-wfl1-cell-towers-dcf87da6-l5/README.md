# Moriah Parcels — Cell Towers

WorldWideView Rust data-source package for `arcgis.dcf87da60256.l5`.

ArcGIS FeatureServer layer 'Cell_Towers' from 'Moriah Parcels_WFL1'. Parcels in Moriah NY classified by acreage value

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dcf87da602564434a42ff50aaf3df354
- Service: https://services2.arcgis.com/LNyGjxxQBXWW0vo0/arcgis/rest/services/Moriah_Parcels_WFL1/FeatureServer
- Layer: `Cell_Towers` (`esriGeometryPoint`)
- Owner: `Owen.Fleury`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
