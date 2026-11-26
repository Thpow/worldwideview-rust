# Albion PA Tornado

WorldWideView Rust data-source package for `arcgis.dfbcd1c792b5.l0`.

ArcGIS FeatureServer layer 'Albion_PA_Tornado' from 'Albion PA Tornado'. Damage summary from the Albion, PA tornado during the May 31, 1985 outbreak. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dfbcd1c792b549e8811e31a9f709eb95
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Albion_PA_Tornado/FeatureServer
- Layer: `Albion_PA_Tornado` (`esriGeometryPoint`)
- Owner: `raelene.campbell_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
