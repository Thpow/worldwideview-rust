# GH Zoning Map — Key Streets

WorldWideView Rust data-source package for `arcgis.4f067bd25561.l0`.

ArcGIS FeatureServer layer 'Key Streets' from 'GH_Zoning_Map_WFL1'. Map of Grand Haven zoning districts

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4f067bd255614de2bf11dcd419c323f8
- Service: https://services2.arcgis.com/nPodhnBI3xr2aJGu/arcgis/rest/services/GH_Zoning_Map_WFL1/FeatureServer
- Layer: `Key Streets` (`esriGeometryPolyline`)
- Owner: `wwplanning`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
