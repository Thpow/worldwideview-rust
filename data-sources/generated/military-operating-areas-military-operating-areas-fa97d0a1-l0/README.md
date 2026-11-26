# Military Operating Areas

WorldWideView Rust data-source package for `arcgis.fa97d0a108a9.l0`.

ArcGIS FeatureServer layer 'Military Operating Areas' from 'Military Operating Areas'. This data set, one of many that are part of the Navy Common Operational Picture, facilitates collaborative planning and enhances situational awareness.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fa97d0a108a94c88b9d67ce013d18540
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/MilitaryOperatingAreas/FeatureServer
- Layer: `Military Operating Areas` (`esriGeometryPolygon`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
