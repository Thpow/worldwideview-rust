# California Wildfire Riskin Oil Fields — Oil and Gas Wells in Wildfires

WorldWideView Rust data-source package for `arcgis.e222465fadde.l2`.

ArcGIS FeatureServer layer 'Oil and Gas Wells in Wildfires' from 'CaliforniaWildfireRiskinOilFields_WFL1'. The map shows where California's wildfires have burned oil fields and the oil and gas wells that have had fires burn over them. Layers California Fire Perimeters For CAL FIRE, timber fires 10 acres or greater, brush fires 30 acres and greater, and grass fires 300 acres or greater are included. For the USFS, there is a 10 acre minimum for fires sinc

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e222465fadde417383d7d770f0576971
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/CaliforniaWildfireRiskinOilFields_WFL1/FeatureServer
- Layer: `Oil and Gas Wells in Wildfires` (`esriGeometryPoint`)
- Owner: `Ferrar@FracTracker.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
