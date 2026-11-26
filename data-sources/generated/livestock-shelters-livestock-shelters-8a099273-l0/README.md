# Livestock shelters

WorldWideView Rust data-source package for `arcgis.8a099273b1db.l0`.

ArcGIS FeatureServer layer 'Livestock_shelters' from 'Livestock_shelters'. מבני בע"ח באשכול כולל מבני בקר וצאן (לא כולל לולים) מקור: משרד החקלאות 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8a099273b1db4d5b827ce9a090a7d1ad
- Service: https://services-eu1.arcgis.com/ad7Ih7XfMSjsg5VY/arcgis/rest/services/Livestock_shelters/FeatureServer
- Layer: `Livestock_shelters` (`esriGeometryPolygon`)
- Owner: `KnowledgeCenterEg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
