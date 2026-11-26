# Vaccine kommunalt data — vacc kom map

WorldWideView Rust data-source package for `arcgis.95f420798b6e.l0`.

ArcGIS FeatureServer layer 'vacc_kom_map' from 'Vaccine kommunalt data'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=95f420798b6e4a3da2395d34f98fa07d
- Service: https://services5.arcgis.com/Hx7l9qUpAnKPyvNz/arcgis/rest/services/Vaccine_kommunalt_data/FeatureServer
- Layer: `vacc_kom_map` (`esriGeometryPolygon`)
- Owner: `MKTH_SSerumInstitut`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
