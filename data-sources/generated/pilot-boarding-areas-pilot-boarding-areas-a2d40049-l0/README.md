# Pilot Boarding Areas

WorldWideView Rust data-source package for `arcgis.a2d400490e60.l0`.

ArcGIS FeatureServer layer 'Pilot Boarding Areas' from 'Pilot Boarding Areas'. Local pilots can board larger vessels in these areas to navigate them safely to a destination port. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a2d400490e604c6e8a9293e661a5845b
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/PilotBoardingAreas/FeatureServer
- Layer: `Pilot Boarding Areas` (`esriGeometryPolygon`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
