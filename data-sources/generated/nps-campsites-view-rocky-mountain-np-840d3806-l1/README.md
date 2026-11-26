# NPS Campsites view — Rocky Mountain NP

WorldWideView Rust data-source package for `arcgis.840d38061b8a.l1`.

ArcGIS FeatureServer layer 'Rocky Mountain NP' from 'NPS Campsites view'. Draft feature class of NPS campsites on the CDT

- ArcGIS item: https://www.arcgis.com/home/item.html?id=840d38061b8a410c935af2cb6f536cff
- Service: https://services8.arcgis.com/WyuHwdftppQLa5KO/arcgis/rest/services/NPS_Campsites_view/FeatureServer
- Layer: `Rocky Mountain NP` (`esriGeometryPoint`)
- Owner: `CDTCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
