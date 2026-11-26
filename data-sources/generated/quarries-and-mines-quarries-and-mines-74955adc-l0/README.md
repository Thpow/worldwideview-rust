# Quarries and Mines

WorldWideView Rust data-source package for `arcgis.74955adcafa8.l0`.

ArcGIS FeatureServer layer 'Quarries and Mines' from 'Quarries and Mines'. This data layer shows quarries and mines in Kansas. These are locations of open areas, holes, or tunnels used to excavate and extract rocks, stones, or other minerals. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=74955adcafa84edfa6548f2495eaadfa
- Service: https://services2.arcgis.com/ZOdjAzAQ2B0f85zi/arcgis/rest/services/Quarries_and_Mines/FeatureServer
- Layer: `Quarries and Mines` (`esriGeometryPoint`)
- Owner: `KS_Geological_Survey`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
