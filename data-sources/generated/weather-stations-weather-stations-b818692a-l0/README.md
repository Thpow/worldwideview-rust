# Weather Stations (PCWA OpenData)

WorldWideView Rust data-source package for `arcgis.b818692a52d7.l0`.

ArcGIS FeatureServer layer 'Weather Stations' from 'Weather_Stations'. GPS'd locations of weather stations used and maintained by Pierce County Surface Water Management.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b818692a52d749acbbafe2dbad5c8bee
- Service: https://services2.arcgis.com/1UvBaQ5y1ubjUPmd/arcgis/rest/services/Weather_Stations/FeatureServer
- Layer: `Weather Stations` (`esriGeometryPoint`)
- Owner: `PCWA_OpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
