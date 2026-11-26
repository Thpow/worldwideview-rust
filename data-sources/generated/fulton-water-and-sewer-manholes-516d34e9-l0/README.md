# Fulton Water and Sewer — Manholes

WorldWideView Rust data-source package for `arcgis.516d34e9e87c.l0`.

ArcGIS FeatureServer layer 'Manholes' from 'Fulton Water and Sewer'. This service contains water and sewer infrastructure data from Fulton County, GA and is not intended for general public consumption.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=516d34e9e87c40cd8828e465172216c5
- Service: https://services1.arcgis.com/bqfNVPUK3HOnCFmA/arcgis/rest/services/Fulton_Water_and_Sewer/FeatureServer
- Layer: `Manholes` (`esriGeometryPoint`)
- Owner: `JohnsCreekGA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
