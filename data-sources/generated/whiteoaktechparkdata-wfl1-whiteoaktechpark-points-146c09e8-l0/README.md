# White Oak Tech Park Data — White Oak Tech Park Points

WorldWideView Rust data-source package for `arcgis.146c09e86c64.l0`.

ArcGIS FeatureServer layer 'WhiteOakTechPark_Points' from 'WhiteOakTechParkData_WFL1'. This data maps out the White Oak Technology Park in Henrico County Virginia. The data creation by Spatial Analysis Lab at the University of Richmond from multiple sources which can be found in feature attributes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=146c09e86c644ba3a1a36f0a1de21d5b
- Service: https://services.arcgis.com/ak2bo87wLfUpMrt1/arcgis/rest/services/WhiteOakTechParkData_WFL1/FeatureServer
- Layer: `WhiteOakTechPark_Points` (`esriGeometryPoint`)
- Owner: `bzizzami_urichmond`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
