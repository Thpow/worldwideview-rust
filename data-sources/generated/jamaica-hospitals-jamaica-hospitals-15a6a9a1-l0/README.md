# Jamaica Hospitals

WorldWideView Rust data-source package for `arcgis.15a6a9a10c66.l0`.

ArcGIS FeatureServer layer 'Jamaica_Hospitals' from 'Jamaica Hospitals'. This data is from The Humanitarian Data Exchange (https://data.humdata.org/dataset/jamaica-healthsites)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=15a6a9a10c6641ea935a0be194eb2d18
- Service: https://services5.arcgis.com/BA4jts8zoOG6R1f0/arcgis/rest/services/Jamaica_Hospitals/FeatureServer
- Layer: `Jamaica_Hospitals` (`esriGeometryPoint`)
- Owner: `jrobinson@foursquare.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
