# Glacier National Park Fires2 — Fires

WorldWideView Rust data-source package for `arcgis.eb73531ed1b7.l0`.

ArcGIS FeatureServer layer 'Fires' from 'Glacier_National_Park_Fires2'. Perimeter definition of the Reynolds Creek and Thompson fires in Glacier National Park during the summer of August 2015. Perimeters defined by difference in Normalized Burn Ratio. Fire polygons from the "Assess Burn Scars with Satellite Imagery" Esri Lesson

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eb73531ed1b74cd2abfbffa0ec7849bd
- Service: https://services.arcgis.com/UnTXoPXBYERF0OH6/arcgis/rest/services/Glacier_National_Park_Fires2/FeatureServer
- Layer: `Fires` (`esriGeometryPolygon`)
- Owner: `NHunt73`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
