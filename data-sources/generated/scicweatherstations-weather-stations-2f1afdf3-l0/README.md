# SCIC Weather Stations

WorldWideView Rust data-source package for `arcgis.2f1afdf3ae7d.l0`.

ArcGIS FeatureServer layer 'Weather Stations' from 'SCICWeatherStations'. SCIC Weather Stations

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2f1afdf3ae7d4eacaf1909080527ced2
- Service: https://services3.arcgis.com/J8xbxiGR8G8xe0p6/arcgis/rest/services/SCICWeatherStations/FeatureServer
- Layer: `Weather Stations` (`esriGeometryPoint`)
- Owner: `BonnieSCIC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
