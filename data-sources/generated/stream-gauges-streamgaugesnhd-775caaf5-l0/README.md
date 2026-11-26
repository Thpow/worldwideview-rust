# Stream Gauges — Stream Gauges NHD

WorldWideView Rust data-source package for `arcgis.775caaf5b088.l0`.

ArcGIS FeatureServer layer 'StreamGaugesNHD' from 'Stream Gauges'. Stream Gage Locations

- ArcGIS item: https://www.arcgis.com/home/item.html?id=775caaf5b0884e5c8c821bcdd2e27cb9
- Service: https://services1.arcgis.com/99lidPhWCzftIe9K/arcgis/rest/services/StreamGaugesNHD/FeatureServer
- Layer: `StreamGaugesNHD` (`esriGeometryPoint`)
- Owner: `plpcoadmin_agol`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
