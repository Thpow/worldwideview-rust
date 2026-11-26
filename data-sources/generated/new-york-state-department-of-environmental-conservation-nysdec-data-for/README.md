# New York State Department of Environmental Conservation (Nysdec) Data for Westchester County

WorldWideView Rust data-source package for `arcgis.1c6756bbb45f.l0`.

ArcGIS FeatureServer layer 'Tidalwet Data' from ' New York State Department of Environmental Conservation (NYSDEC) Data for Westchester County'. This is a group of data downloaded from the DEC and edited to show only features in Westchester County. These datasets are not maintained by Westchester County GIS and there is no defined schedule for future downloads from NYSDEC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1c6756bbb45f4eff913a7f85e7e5669d
- Service: https://services.arcgis.com/XKEHpOulfycN9cGC/arcgis/rest/services/DECdata/FeatureServer
- Layer: `Tidalwet Data` (`esriGeometryPolygon`)
- Owner: `datahub_wcgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
