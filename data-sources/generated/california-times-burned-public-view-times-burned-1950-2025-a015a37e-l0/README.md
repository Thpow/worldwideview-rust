# California Times Burned - Public view

WorldWideView Rust data-source package for `arcgis.a015a37ef329.l0`.

ArcGIS FeatureServer layer 'Times Burned (1950–2025)' from 'California Times Burned - Public view'. This data provides information on the number of times an area burned from 1950–2025 for fires greater than one acre. The California Department of Forestry and Fire Protection's Fire and Resource Assessment Program (FRAP) performs this analysis after each publication of the Historical Fire Perimeter data annually in the spring. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a015a37ef3294e18ad5c89afc9d09bd7
- Service: https://services1.arcgis.com/jUJYIo9tSA7EHvfZ/arcgis/rest/services/California_Times_Burned_Public_View/FeatureServer
- Layer: `Times Burned (1950–2025)` (`esriGeometryPolygon`)
- Owner: `egis.CALFIRE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
