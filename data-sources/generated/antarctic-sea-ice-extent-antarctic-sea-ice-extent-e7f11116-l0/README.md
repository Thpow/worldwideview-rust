# Antarctic Sea Ice Extent

WorldWideView Rust data-source package for `arcgis.e7f11116c0bc.l0`.

ArcGIS FeatureServer layer 'Antarctic Sea Ice Extent' from 'Antarctic Sea Ice Extent'. Monthly average sea ice extent in the Southern Hemisphere. Extent data is sourced from the National Snow and Ice Data Center (NSIDC).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e7f11116c0bc42fb8c7c4d1b1d70eceb
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/seaice_extent_S_v1/FeatureServer
- Layer: `Antarctic Sea Ice Extent` (`esriGeometryPolygon`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
