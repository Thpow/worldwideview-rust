# CAL FIRE Damage Inspection (DINS) Data — Postfire

WorldWideView Rust data-source package for `arcgis.994d3dc45696.l0`.

ArcGIS FeatureServer layer 'POSTFIRE' from 'CAL FIRE Damage Inspection (DINS) Data'. CAL FIRE Damage Inspection Program (DINS) database of structures damaged and destroyed by wildland fire in California since 2013 as documented by CAL FIRE and partnering agencies. Structures damaged by fire prior to 2013 do not have a digital record. Fires in LRA or FRA responsibility areas may or may not be included. Beginning in 2018 the DINS Pro

- ArcGIS item: https://www.arcgis.com/home/item.html?id=994d3dc4569640caadbbc3198d5a3da1
- Service: https://services1.arcgis.com/jUJYIo9tSA7EHvfZ/arcgis/rest/services/POSTFIRE_MASTER_DATA_SHARE/FeatureServer
- Layer: `POSTFIRE` (`esriGeometryPoint`)
- Owner: `dins.CALFIRE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
