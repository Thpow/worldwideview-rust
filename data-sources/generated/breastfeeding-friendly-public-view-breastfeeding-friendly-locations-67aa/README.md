# Breastfeeding Friendly Public View — Breastfeeding Friendly Locations

WorldWideView Rust data-source package for `arcgis.67aa30c4d9c2.l0`.

ArcGIS FeatureServer layer 'Breastfeeding Friendly Locations' from 'Breastfeeding_Friendly_Public_View'. Hosted Feature layer that identifies maternity centers, child care providers, workplaces and health departments recognized as Breastfeeding Friendly. Publicly accessible view for anonymous access and usage in public-facing maps. This needs to stay at public to make sure that all of the maps on the website are veiwable by the public. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=67aa30c4d9c24b0bbecede7cf950bff5
- Service: https://services1.arcgis.com/RQG3sksSXcoDoIfj/arcgis/rest/services/Breastfeeding_Friendly_Public_View/FeatureServer
- Layer: `Breastfeeding Friendly Locations` (`esriGeometryPoint`)
- Owner: `liana.schreiber_MDH`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
