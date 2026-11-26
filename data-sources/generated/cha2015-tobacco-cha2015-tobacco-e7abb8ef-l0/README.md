# CHA2015 tobacco

WorldWideView Rust data-source package for `arcgis.e7abb8efb162.l0`.

ArcGIS FeatureServer layer 'CHA2015_tobacco' from 'CHA2015_tobacco'. From the 2015 CHA: adult smoking prevalence, smoking-attributable mortality rate, and secondhand smoke exposure at home among children.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e7abb8efb1624bd3a22391967f32fd44
- Service: https://services.arcgis.com/fLeGjb7u4uXqeF9q/arcgis/rest/services/CHA2015_tobacco/FeatureServer
- Layer: `CHA2015_tobacco` (`esriGeometryPolygon`)
- Owner: `Jasmine.Jones@phila.gov_phl`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
