# ITD DDI Published — ITD DDI Signs

WorldWideView Rust data-source package for `arcgis.d07b82824a35.l1`.

ArcGIS FeatureServer layer 'ITD DDI Signs' from 'ITD DDI _ PUBLISHED'. 2024 ITD Diverging Diamond Interchanges (DDI) showing vehicle & Pedestrian movement, including roadway, sidewalk, crosswalks, traffic signaling, pavement markings, curbs, etc.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d07b82824a3549c89658bf378175e0db
- Service: https://services1.arcgis.com/EiEr2xT4gB5AIOtc/arcgis/rest/services/ITD_DDI___PUBLISHED/FeatureServer
- Layer: `ITD DDI Signs` (`esriGeometryPoint`)
- Owner: `faron.young`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
