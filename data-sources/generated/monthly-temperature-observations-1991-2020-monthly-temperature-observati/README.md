# Monthly Temperature Observations 1991-2020

WorldWideView Rust data-source package for `arcgis.a58146dc208a.l0`.

ArcGIS FeatureServer layer 'Monthly Temperature Observations 1991-2020' from 'Monthly Temperature Observations 1991-2020'. Monthly averages of surface temperature (°C) for 1991-2020 from HadUK gridded data (v1.1.0.0), provided on a 2km British National Grid (BNG). This dataset forms part of the Met Office Climate Data Portal service where other datasets, help and guidance can be found: https://climatedataportal.metoffice.gov.uk/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a58146dc208a4563887afdfc55e52b82
- Service: https://services.arcgis.com/Lq3V5RFuTBC9I7kv/arcgis/rest/services/Monthly_Temperature_Observations_1991_2020/FeatureServer
- Layer: `Monthly Temperature Observations 1991-2020` (`esriGeometryPolygon`)
- Owner: `MetOffice_data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
