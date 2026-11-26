# Protected Marine Sites — Nature Reserves

WorldWideView Rust data-source package for `arcgis.5a214b5a9f36.l0`.

ArcGIS FeatureServer layer 'Nature Reserves' from 'Protected Marine Sites'. A number of European Directives, international conventions, and associated national legislation underpin protection of Ireland’s marine environment. Ireland has an extensive existing network of protected marine sites, including Special Areas of Conservation (SACs) and Special Protection Areas (SPAs) designated under the European Nature Directives. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5a214b5a9f36488890304f71f474cdd6
- Service: https://services-eu1.arcgis.com/jD89j6JX786MpRBU/arcgis/rest/services/NMPF_5_1_2_Protected_Marine_Sites_96195/FeatureServer
- Layer: `Nature Reserves` (`esriGeometryPoint`)
- Owner: `marineplanningadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
