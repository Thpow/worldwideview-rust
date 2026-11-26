# My storm — Forecast Position

WorldWideView Rust data-source package for `arcgis.83122ab74894.l0`.

ArcGIS FeatureServer layer 'Forecast Position' from 'My storm feature layer'. This layer describes the observed path, forecast track, and intensity of tropical cyclone activity (hurricanes, typhoons, cyclones) from the National Hurricane Center (NHC) and Joint Typhoon Warning Center (JTWC).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=83122ab74894455683bc0e0acf67215d
- Service: https://services6.arcgis.com/5p93GNVRNLC9qdjG/arcgis/rest/services/My_storm_feature_layer/FeatureServer
- Layer: `Forecast Position` (`esriGeometryPoint`)
- Owner: `emil.soderling`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
