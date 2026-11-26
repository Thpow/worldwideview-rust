# Georgia Military Sites — Military Bases

WorldWideView Rust data-source package for `arcgis.0293f3669d2b.l0`.

ArcGIS FeatureServer layer 'Military Bases' from 'Georgia Military Sites'. This geospatial dataset contains the authoritative point locations and (where available) boundaries of Department of Defense sites, commonly referred to as installations, ranges, training areas, bases, forts, camps, armories, centers, etc. These installations are, in many cases, comprised of a number of subordinate sites. This list does not necessa

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0293f3669d2b43f7b3de9d525c75c3e1
- Service: https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_Military_Bases/FeatureServer
- Layer: `Military Bases` (`esriGeometryPolygon`)
- Owner: `layermanager`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
