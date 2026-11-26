# PV1 BaseMap — Primary Addresses

WorldWideView Rust data-source package for `arcgis.d0b355b1ceb5.l0`.

ArcGIS FeatureServer layer 'Primary Addresses' from 'PV1_BaseMap'. This is a web layer containing some basic basemap features like city limits and addressing

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d0b355b1ceb54e0fa9461f10b50d402e
- Service: https://services3.arcgis.com/H1fomogcAqX4720J/arcgis/rest/services/PV1_BaseMap/FeatureServer
- Layer: `Primary Addresses` (`esriGeometryPoint`)
- Owner: `nickn@grandisland.com`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
