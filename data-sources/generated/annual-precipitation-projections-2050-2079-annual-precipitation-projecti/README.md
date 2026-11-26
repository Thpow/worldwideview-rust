# Annual Precipitation Projections 2050-2079

WorldWideView Rust data-source package for `arcgis.cab53164a3b3.l0`.

ArcGIS FeatureServer layer 'Annual Precipitation Projections 2050-2079' from 'Annual Precipitation Projections 2050-2079'. Annual averages of precipitation (mm/day) for 2050-2079 from the UK Climate Projections (UKCP18) high emissions scenario (RCP8.5). Provided on a 12km British National Grid (BNG). This dataset forms part of the Met Office Climate Data Portal service where other datasets can be found: https://climatedataportal.metoffice.gov.uk/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cab53164a3b34e9e9bec5df22484d90a
- Service: https://services.arcgis.com/Lq3V5RFuTBC9I7kv/arcgis/rest/services/Rainfall_average_annual_2050_79_rcp85/FeatureServer
- Layer: `Annual Precipitation Projections 2050-2079` (`esriGeometryPolygon`)
- Owner: `MetOffice_data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
