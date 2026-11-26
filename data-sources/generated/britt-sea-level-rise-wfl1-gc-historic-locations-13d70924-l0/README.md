# Britt Sea Level Rise — GC Historic Locations

WorldWideView Rust data-source package for `arcgis.13d709241687.l0`.

ArcGIS FeatureServer layer 'GC_Historic_Locations' from 'Britt_Sea_Level_Rise_WFL1'. Seal Level Rise according to NOAA from 1 to 9ft

- ArcGIS item: https://www.arcgis.com/home/item.html?id=13d70924168745a8bd078679ccc49a5c
- Service: https://services1.arcgis.com/ROSiDsWkQXhsUAs0/arcgis/rest/services/Britt_Sea_Level_Rise_WFL1/FeatureServer
- Layer: `GC_Historic_Locations` (`esriGeometryPoint`)
- Owner: `bdjameson_BSUMaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
