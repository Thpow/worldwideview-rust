# Munitions and Explosives of Concern

WorldWideView Rust data-source package for `arcgis.c28b230c336b.l0`.

ArcGIS FeatureServer layer 'Munitions and Explosives of Concern' from 'Munitions and Explosives of Concern'. Military munitions such as unexploded ordnance, discarded military munitions, or munitions constituents pose significant risks on land and in water.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c28b230c336b472e979723d15ede22e7
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/MunitionsExplosivesConcern/FeatureServer
- Layer: `Munitions and Explosives of Concern` (`esriGeometryPolygon`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
