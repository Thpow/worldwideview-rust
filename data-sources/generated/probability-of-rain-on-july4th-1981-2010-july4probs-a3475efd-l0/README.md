# July4probs

WorldWideView Rust data-source package for `arcgis.a3475efd6dda.l0`.

ArcGIS FeatureServer layer 'July4probs' from 'Probability of Rain on July4th (1981-2010)'. These data contain the historic probability of there being at least a tenth of an inch of rain on July 4 based on the 1981-2010 U.S. Climate Normals from NOAA's National Centers for Environmental Information. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a3475efd6dda43c690a456dd01c8d5fb
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/July4probs/FeatureServer
- Layer: `July4probs` (`esriGeometryPoint`)
- Owner: `oar.cee_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
