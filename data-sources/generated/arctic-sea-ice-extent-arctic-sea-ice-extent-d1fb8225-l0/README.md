# Arctic Sea Ice Extent (esri livefeeds2)

WorldWideView Rust data-source package for `arcgis.d1fb8225058e.l0`.

ArcGIS FeatureServer layer 'Arctic Sea Ice Extent' from 'Arctic Sea Ice Extent'. Monthly average sea ice extent in the Northern Hemisphere. Extent data is sourced from the National Snow and Ice Data Center (NSIDC).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d1fb8225058e4a0d96ead7b9a574a652
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/seaice_extent_N_v1/FeatureServer
- Layer: `Arctic Sea Ice Extent` (`esriGeometryPolygon`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
