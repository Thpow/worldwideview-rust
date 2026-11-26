# Initial Damage Assessment Point May 10, 2024 - Public View — IDA Points May 2024

WorldWideView Rust data-source package for `arcgis.0d712e98a148.l1`.

ArcGIS FeatureServer layer 'IDA_Points_May_2024' from 'Initial Damage Assessment Point May 10, 2024 - Public View'. This feature layer view displays Initial Damage Assessment points for a severe weather event that occurred on May 10, 2024 in Tallahassee and Leon County, Florida. This publicly shared view is used in multiple dashboards and web applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0d712e98a1484f36bf7560cccfeafcdc
- Service: https://services.arcgis.com/ptvDyBs1KkcwzQNJ/arcgis/rest/services/IDA_Points_May_2024_Public_View/FeatureServer
- Layer: `IDA_Points_May_2024` (`esriGeometryPoint`)
- Owner: `admin_emgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
