# CA Drought Monitor view — CA Drought Monitor

WorldWideView Rust data-source package for `arcgis.f2a46710db5d.l10`.

ArcGIS FeatureServer layer 'CA Drought Monitor' from 'CA Drought Monitor view'. CA Drought Intensity Impacts based on California Counties.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f2a46710db5d47f4b71730312d450bda
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/CA_Drought_Monitor_view/FeatureServer
- Layer: `CA Drought Monitor` (`esriGeometryPolygon`)
- Owner: `Hans.Frederiksen@CalOES.ca.gov_CalEMA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
