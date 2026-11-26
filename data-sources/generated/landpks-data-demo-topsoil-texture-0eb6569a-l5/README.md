# LandPKS Data Demo — Topsoil Texture

WorldWideView Rust data-source package for `arcgis.0eb6569a8131.l5`.

ArcGIS FeatureServer layer 'Topsoil Texture' from 'LandPKS_Data_Demo'. This map service demonstrates some of the data collected via two mobile and web applications of the Land Potential Knowledge System: LandInfo and LandCover. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0eb6569a81314f10aa5068b7bab598da
- Service: https://services1.arcgis.com/CDe8d2aaeFz4FBy6/arcgis/rest/services/LandPKS_Data_Demo/FeatureServer
- Layer: `Topsoil Texture` (`esriGeometryPoint`)
- Owner: `GeoXplore`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
