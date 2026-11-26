# Weather Stations RAWS

WorldWideView Rust data-source package for `arcgis.8f96f93d0831.l0`.

ArcGIS FeatureServer layer 'FED_MTO_SBC_RAWS_20190930' from 'Weather_Stations_RAWS'. Remote Automated Weather Stations (RAWS) in Santa Barbara County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8f96f93d083142b2989dfab29882c3b9
- Service: https://services.arcgis.com/12ZpLdNBJek66bmF/arcgis/rest/services/Weather_Stations_RAWS/FeatureServer
- Layer: `FED_MTO_SBC_RAWS_20190930` (`esriGeometryPoint`)
- Owner: `SantaBarbaraCountyFire`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
