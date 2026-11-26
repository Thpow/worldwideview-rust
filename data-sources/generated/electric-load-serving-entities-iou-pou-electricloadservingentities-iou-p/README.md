# Electric Load Serving Entities (IOU & POU)

WorldWideView Rust data-source package for `arcgis.30410214d637.l0`.

ArcGIS FeatureServer layer 'ElectricLoadServingEntities_IOU_POU' from 'Electric Load Serving Entities (IOU & POU)'. This layer represents Investor-Owned Utilities (IOUs) and Publicly Owned Utilities (POUs) electric service territories in the state of California. Other electric load serving entities are available here: https://cecgis-caenergy.opendata.arcgis.com/datasets/CAEnergy::electric-load-serving-entities-other/about

- ArcGIS item: https://www.arcgis.com/home/item.html?id=30410214d637434ba1003cbdcc32cf55
- Service: https://services3.arcgis.com/bWPjFyq029ChCGur/arcgis/rest/services/ElectricLoadServingEntities_IOU_POU/FeatureServer
- Layer: `ElectricLoadServingEntities_IOU_POU` (`esriGeometryPolygon`)
- Owner: `GBlossom_CAEnergy`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
