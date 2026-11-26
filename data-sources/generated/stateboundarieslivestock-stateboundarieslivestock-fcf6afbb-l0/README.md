# State Boundaries Livestock

WorldWideView Rust data-source package for `arcgis.fcf6afbbef72.l0`.

ArcGIS FeatureServer layer 'StateBoundariesLivestock' from 'StateBoundariesLivestock'. US states with livestock headcounts (cattle and calves, hogs, broilers, layers, turkeys, sheep and lambs, goats) from NASS 2017 census

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fcf6afbbef724d2bba7040d72ee62573
- Service: https://services1.arcgis.com/jWQlP64OuwDh6GGX/arcgis/rest/services/StateBoundariesLivestock/FeatureServer
- Layer: `StateBoundariesLivestock` (`esriGeometryPolygon`)
- Owner: `OKStateGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
