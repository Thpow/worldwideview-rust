# IDA Points Hurricane Debby - Public View — IDA Points August 2024

WorldWideView Rust data-source package for `arcgis.b61c2a6b8100.l4`.

ArcGIS FeatureServer layer 'IDA_Points_August_2024' from 'IDA Points Hurricane Debby - Public View'. This is a publicly available feature layer view of initial damage assessment points in Tallahassee and Leon County, Florida resulting from Hurricane Debby that occurred in August of 2024. This view is used for dashboards and situational awareness applications it is not editable.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b61c2a6b8100474c92a6cab2abca39c4
- Service: https://services.arcgis.com/ptvDyBs1KkcwzQNJ/arcgis/rest/services/IDA_Points_August_2024_Public_View/FeatureServer
- Layer: `IDA_Points_August_2024` (`esriGeometryPoint`)
- Owner: `admin_emgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
