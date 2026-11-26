# EPC Basemap Data (public) — Parks (USFS)

WorldWideView Rust data-source package for `arcgis.c33beac25b3a.l6`.

ArcGIS FeatureServer layer 'Parks (USFS)' from 'EPC Basemap Data (public)'. El Paso County basemap data for public use maps. This dataset contains layers created and maintained by El Paso County GIS.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c33beac25b3a46a5b2f89dde6232a7a8
- Service: https://services3.arcgis.com/6Y56Ohy0RCFlntCT/arcgis/rest/services/EPC_Basemap_Data_DSP/FeatureServer
- Layer: `Parks (USFS)` (`esriGeometryPolygon`)
- Owner: `dpwagol`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
