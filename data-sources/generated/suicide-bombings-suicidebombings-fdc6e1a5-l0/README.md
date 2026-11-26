# Suicide bombings

WorldWideView Rust data-source package for `arcgis.fdc6e1a540cb.l0`.

ArcGIS FeatureServer layer 'Suicidebombings' from 'Suicide_bombings'. Suicide bombings in Lebanon, Israel, and Palestinian territories, 1981-2011. Size of dots indicates number of people killed. Blue indicates no casualties.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fdc6e1a540cb41bf8d580668b4c688c8
- Service: https://services1.arcgis.com/aPXzI1wanSZRiYh1/arcgis/rest/services/Suicide_bombings/FeatureServer
- Layer: `Suicidebombings` (`esriGeometryPoint`)
- Owner: `dasil1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
