# aasg geothermaldataset — locations wellheaders

WorldWideView Rust data-source package for `arcgis.7b39964a182d.l0`.

ArcGIS FeatureServer layer 'locations_wellheaders' from 'aasg_geothermaldataset'. The National Geothermal Data System (NGDS) is a distributed, interoperable network of data collected from state geological surveys across all fifty states and the nation’s leading academic geothermal centers (https://data.geothermaldata.org). The system houses a variety of geoscientific data ranging from text reports, geologic maps, photo imagery, 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7b39964a182d4abdaccc2b064e47721b
- Service: https://services1.arcgis.com/Ezk9fcjSUkeadg6u/arcgis/rest/services/ngdsdata/FeatureServer
- Layer: `locations_wellheaders` (`esriGeometryPoint`)
- Owner: `leahzaitlin_uagis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
