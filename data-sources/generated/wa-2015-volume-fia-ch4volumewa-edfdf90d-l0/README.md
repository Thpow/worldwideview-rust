# WA 2015 Volume FIA — Ch4VolumeWA

WorldWideView Rust data-source package for `arcgis.edfdf90d6923.l0`.

ArcGIS FeatureServer layer 'Ch4VolumeWA' from 'WA_2015_Volume_FIA'. FIA 2015 Washington, total live tree volume on forest land (million cubic feet) by county.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=edfdf90d69234cfa8fcdaf9b1b6e5d2e
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/WA_2015_Volume_FIA/FeatureServer
- Layer: `Ch4VolumeWA` (`esriGeometryPolygon`)
- Owner: `USFS_PNW_FIA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
