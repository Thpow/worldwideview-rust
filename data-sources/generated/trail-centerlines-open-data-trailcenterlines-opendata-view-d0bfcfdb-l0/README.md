# Trail Centerlines - Open Data — Trail Centerlines OpenData View

WorldWideView Rust data-source package for `arcgis.d0bfcfdb216f.l0`.

ArcGIS FeatureServer layer 'TrailCenterlines_OpenData_View' from 'Trail Centerlines - Open Data'. This data represents Three River Park District's network of park trails, regional trails, and connecting state trails for Open Data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d0bfcfdb216f4a1eaf2ac3e262441bdc
- Service: https://gis.trpdmn.org/traditional/rest/services/TrailCenterlines_Public_Viewing/FeatureServer
- Layer: `TrailCenterlines_OpenData_View` (`esriGeometryPolyline`)
- Owner: `gisadmin@trpd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
