# 2019 Race Features — RelaySpot

WorldWideView Rust data-source package for `arcgis.18eb555f167a.l0`.

ArcGIS FeatureServer layer 'RelaySpot' from '2019RaceFeatures'. These Features are for the Teton Dam race. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=18eb555f167a4117852fb6695b0edf75
- Service: https://services1.arcgis.com/EiEr2xT4gB5AIOtc/arcgis/rest/services/2019RaceFeatures/FeatureServer
- Layer: `RelaySpot` (`esriGeometryPoint`)
- Owner: `cole.hibbard`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
