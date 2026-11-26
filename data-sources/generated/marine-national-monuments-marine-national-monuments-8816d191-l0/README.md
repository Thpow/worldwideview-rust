# Marine National Monuments

WorldWideView Rust data-source package for `arcgis.8816d191d020.l0`.

ArcGIS FeatureServer layer 'Marine National Monuments' from 'Marine National Monuments'. Marine national monuments safeguard ocean ecosystems and preserve biodiversity, cultural heritage, and essential marine environments for future generations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8816d191d02040ba9230b587a38b7aef
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/MarineNationalMonuments/FeatureServer
- Layer: `Marine National Monuments` (`esriGeometryPolygon`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
