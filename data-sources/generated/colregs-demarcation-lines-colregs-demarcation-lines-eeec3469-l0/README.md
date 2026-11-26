# Colregs Demarcation Lines

WorldWideView Rust data-source package for `arcgis.eeec34697952.l0`.

ArcGIS FeatureServer layer 'COLREGS Demarcation Lines' from 'COLREGS Demarcation Lines'. COLREGS demarcation lines are the boundaries set by the U.S. Coast Guard separating waters governed by U.S. Inland Navigation Rules (inside the line) and COLREGS (outside the line). COLREGS are the international laws adopted by the International Maritime Organization and apply to the high seas and all waters connected to them that are navigable by 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eeec3469795243f7bf91861e00fb6f40
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/COLREGSDemarcationLines/FeatureServer
- Layer: `COLREGS Demarcation Lines` (`esriGeometryPolyline`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
