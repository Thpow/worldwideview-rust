# Waterflood Areas — Waterflood

WorldWideView Rust data-source package for `arcgis.6e2bed503ba6.l0`.

ArcGIS FeatureServer layer 'Waterflood' from 'Waterflood Areas'. This data layer shows waterflood areas for oil production in Kansas. These are areas where water or fluids have been injected into wells to enhance oil recovery. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6e2bed503ba6409d8d7ff0db9928b45d
- Service: https://services2.arcgis.com/ZOdjAzAQ2B0f85zi/arcgis/rest/services/Waterflood/FeatureServer
- Layer: `Waterflood` (`esriGeometryPolygon`)
- Owner: `KS_Geological_Survey`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
