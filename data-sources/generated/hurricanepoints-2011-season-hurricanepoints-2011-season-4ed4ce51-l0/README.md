# Hurricane Points 2011 Season

WorldWideView Rust data-source package for `arcgis.4ed4ce51f2ab.l0`.

ArcGIS FeatureServer layer 'HurricanePoints_2011_Season' from 'HurricanePoints_2011_Season'. This layer shows tropical cyclone points globally for the 2011 season. Points are symbolized according to their wind speed in knots. Data source: IBTrACS dataset developed by NOAA National Climatic Data Center.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4ed4ce51f2ab46ddb2a72b9c1c18ebed
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/HurricanePoints_2011_Season/FeatureServer
- Layer: `HurricanePoints_2011_Season` (`esriGeometryPoint`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
