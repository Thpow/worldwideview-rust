# All Colorado Parks and Wildlife Administrative Boundary Data Web Services — CPW Offices

WorldWideView Rust data-source package for `arcgis.0c363dc22a4a.l28`.

ArcGIS FeatureServer layer 'CPW Offices' from 'All Colorado Parks and Wildlife Administrative Boundary Data Web Services'. CPW Administrative Boundary AGOL hosted web service data to provide public access to CPW data including CPW Facilities, Roads, Trails, Gold Medal Waters, Property Ownership, Game Management Units, Walk In Access Program, and Organizational Boundaries

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0c363dc22a4a4d11b8c157015de8b704
- Service: https://services5.arcgis.com/ttNGmDvKQA7oeDQ3/ArcGIS/rest/services/CPWAdminData/FeatureServer
- Layer: `CPW Offices` (`esriGeometryPoint`)
- Owner: `rsaccoCPW`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
