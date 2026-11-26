# ccchc Network — ccchcStops

WorldWideView Rust data-source package for `arcgis.226e39117d8b.l0`.

ArcGIS FeatureServer layer 'ccchcStops' from 'ccchcNetwork'. Feature layer set for the Baltimore City-wide Charm City Circulator and Harbor Connector (CCCHC) network.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=226e39117d8b4fc5aafbd3ba214d7466
- Service: https://services3.arcgis.com/ZTvQ9NuONePFYofE/arcgis/rest/services/ccchcNetwork/FeatureServer
- Layer: `ccchcStops` (`esriGeometryPoint`)
- Owner: `baltimoreDOT_plan`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
